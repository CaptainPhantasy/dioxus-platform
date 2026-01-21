use std::path::{Path, PathBuf};
use anyhow::{Result, Context};

/// Path Sanitizer - prevents directory traversal and ensures safe file operations
pub struct PathSanitizer {
    allowed_base_dirs: Vec<PathBuf>,
}

impl PathSanitizer {
    /// Create a new PathSanitizer with allowed base directories
    pub fn new(allowed_base_dirs: Vec<PathBuf>) -> Self {
        Self {
            allowed_base_dirs,
        }
    }

    /// Sanitize a path to prevent directory traversal attacks
    pub fn sanitize(&self, user_path: &str) -> Result<PathBuf> {
        let path = PathBuf::from(user_path);
        
        // Clean the path (resolve .., ., etc.)
        let cleaned = path_clean::PathClean::clean(&path);
        
        // Check if the path is absolute
        if cleaned.is_absolute() {
            // For absolute paths, check if it's under an allowed directory
            let is_allowed = self.allowed_base_dirs
                .iter()
                .any(|base| cleaned.starts_with(base));
            
            if !is_allowed {
                return Err(anyhow::anyhow!(
                    "Path {:?} is not under allowed directories: {:?}",
                    cleaned,
                    self.allowed_base_dirs
                ));
            }
            
            return Ok(cleaned);
        }
        
        // For relative paths, resolve against first allowed directory
        if let Some(base_dir) = self.allowed_base_dirs.first() {
            let resolved = base_dir.join(&cleaned);
            let absolute = path_clean::PathClean::clean(&resolved);
            
            // Double-check that the resolved path is still under the base directory
            if absolute.starts_with(base_dir) {
                Ok(absolute)
            } else {
                Err(anyhow::anyhow!(
                    "Resolved path {:?} escapes base directory {:?}",
                    absolute,
                    base_dir
                ))
            }
        } else {
            Err(anyhow::anyhow!("No allowed base directories configured"))
        }
    }

    /// Validate that a path is safe to write to
    pub fn validate_write_path(&self, path: &Path) -> Result<()> {
        // Check if path tries to escape
        let path_str = path.to_string_lossy();
        if path_str.contains("..") {
            return Err(anyhow::anyhow!("Path contains parent directory references"));
        }
        
        // Ensure parent directory exists or can be created
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() && !parent.exists() {
                return Err(anyhow::anyhow!(
                    "Parent directory does not exist: {:?}",
                    parent
                ));
            }
        }
        
        Ok(())
    }
}

impl Default for PathSanitizer {
    fn default() -> Self {
        // Allow current directory by default
        Self::new(vec![std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_prevents_directory_traversal() {
        let sanitizer = PathSanitizer::new(vec![PathBuf::from("/tmp/allowed")]);
        
        // Should block paths that try to escape
        let malicious = "/tmp/allowed/../../etc/passwd";
        assert!(sanitizer.sanitize(malicious).is_err());
    }

    #[test]
    fn test_allows_safe_paths() {
        let sanitizer = PathSanitizer::new(vec![PathBuf::from("/tmp/allowed")]);
        
        // Should allow safe paths
        let safe = "/tmp/allowed/subdir/file.txt";
        assert!(sanitizer.sanitize(safe).is_ok());
    }
}
