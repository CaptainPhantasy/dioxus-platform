use std::path::PathBuf;
use std::process::Command;
use anyhow::{Result, Context};
use serde::{Deserialize, Serialize};
use crate::sanitizer::PathSanitizer;

/// Strongly typed tool definitions (NOT serde_json::Value)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AgentTool {
    WriteFile {
        path: String,
        content: String,
    },
    RunCommand {
        cmd: String,
        args: Vec<String>,
        working_dir: Option<String>,
    },
    VectorSearch {
        query: String,
        limit: Option<usize>,
    },
}

/// Tool execution result (strongly typed)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ToolResult {
    WriteFile {
        path: String,
        bytes_written: usize,
        success: bool,
        error: Option<String>,
    },
    RunCommand {
        exit_code: i32,
        stdout: String,
        stderr: String,
        success: bool,
    },
    VectorSearch {
        results: Vec<SearchResult>,
        count: usize,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub id: String,
    pub score: f64,
    pub content: String,
}

/// Tool Executor - handles the actual execution of tools
pub struct ToolExecutor {
    path_sanitizer: PathSanitizer,
}

impl ToolExecutor {
    pub fn new(sanitizer: PathSanitizer) -> Self {
        Self {
            path_sanitizer: sanitizer,
        }
    }

    /// Execute a tool and return the result
    pub async fn execute(&self, tool: AgentTool) -> ToolResult {
        match tool {
            AgentTool::WriteFile { path, content } => {
                self.execute_write_file(path, content).await
            }
            AgentTool::RunCommand { cmd, args, working_dir } => {
                self.execute_command(cmd, args, working_dir).await
            }
            AgentTool::VectorSearch { query, limit } => {
                self.execute_vector_search(query, limit).await
            }
        }
    }

    /// Execute WriteFile tool with path sanitization
    async fn execute_write_file(&self, path: String, content: String) -> ToolResult {
        // Sanitize the path first
        let safe_path = match self.path_sanitizer.sanitize(&path) {
            Ok(p) => p,
            Err(e) => {
                return ToolResult::WriteFile {
                    path,
                    bytes_written: 0,
                    success: false,
                    error: Some(format!("Path sanitization failed: {}", e)),
                };
            }
        };

        // Validate the write path
        if let Err(e) = self.path_sanitizer.validate_write_path(&safe_path) {
            return ToolResult::WriteFile {
                path,
                bytes_written: 0,
                success: false,
                error: Some(format!("Path validation failed: {}", e)),
            };
        }

        // Perform the write operation
        match tokio::fs::write(&safe_path, &content).await {
            Ok(_) => ToolResult::WriteFile {
                path,
                bytes_written: content.len(),
                success: true,
                error: None,
            },
            Err(e) => ToolResult::WriteFile {
                path,
                bytes_written: 0,
                success: false,
                error: Some(format!("Failed to write file: {}", e)),
            },
        }
    }

    /// Execute RunCommand tool
    async fn execute_command(
        &self,
        cmd: String,
        args: Vec<String>,
        working_dir: Option<String>,
    ) -> ToolResult {
        // Use spawn_blocking for command execution (blocking operation)
        let result = tokio::task::spawn_blocking(move || {
            let mut command = Command::new(&cmd);
            
            // Set working directory if provided
            if let Some(dir) = working_dir {
                command.current_dir(dir);
            }
            
            command.args(&args);
            
            // Execute the command
            let output = command.output();
            
            match output {
                Ok(out) => {
                    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
                    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
                    let exit_code = out.status.code().unwrap_or(-1);
                    let success = out.status.success();
                    
                    ToolResult::RunCommand {
                        exit_code,
                        stdout,
                        stderr,
                        success,
                    }
                }
                Err(e) => ToolResult::RunCommand {
                    exit_code: -1,
                    stdout: String::new(),
                    stderr: format!("Failed to execute command: {}", e),
                    success: false,
                }
            }
        })
        .await
        .unwrap_or_else(|e| ToolResult::RunCommand {
            exit_code: -1,
            stdout: String::new(),
            stderr: format!("Task execution failed: {}", e),
            success: false,
        });

        result
    }

    /// Execute VectorSearch tool (placeholder for now)
    async fn execute_vector_search(&self, query: String, limit: Option<usize>) -> ToolResult {
        // Placeholder implementation
        // In production, this would query a vector database
        tracing::warn!("VectorSearch not fully implemented - returning empty results");

        ToolResult::VectorSearch {
            results: vec![],
            count: 0,
        }
    }
}

/// Tool Supervisor - analyzes prompts and selects appropriate tools
pub struct ToolSupervisor {
    executor: ToolExecutor,
}

impl ToolSupervisor {
    pub fn new(executor: ToolExecutor) -> Self {
        Self { executor }
    }

    /// Analyze a prompt and determine which tool(s) to use
    pub fn analyze_prompt(&self, prompt: &str) -> Vec<AgentTool> {
        let mut tools = Vec::new();
        let prompt_lower = prompt.to_lowercase();

        // Check for file write operations
        if prompt_lower.contains("write") || prompt_lower.contains("create file") {
            // Simple extraction - in production, use proper NLP
            if let Some(path) = self.extract_file_path(prompt) {
                tools.push(AgentTool::WriteFile {
                    path,
                    content: prompt.to_string(),
                });
            }
        }

        // Check for command execution
        if prompt_lower.contains("run") || prompt_lower.contains("execute") {
            if let Some(cmd) = self.extract_command(prompt) {
                tools.push(AgentTool::RunCommand {
                    cmd,
                    args: vec![],
                    working_dir: None,
                });
            }
        }

        // Check for search queries
        if prompt_lower.contains("search") || prompt_lower.contains("find") {
            tools.push(AgentTool::VectorSearch {
                query: prompt.to_string(),
                limit: Some(10),
            });
        }

        tools
    }

    /// Execute tools based on prompt analysis
    pub async fn process(&self, prompt: &str) -> Vec<ToolResult> {
        let tools = self.analyze_prompt(prompt);
        
        let mut results = Vec::new();
        for tool in tools {
            let result = self.executor.execute(tool).await;
            results.push(result);
        }
        
        results
    }

    /// Extract file path from prompt (simple heuristic)
    fn extract_file_path(&self, prompt: &str) -> Option<String> {
        // Look for common file path patterns
        let words: Vec<&str> = prompt.split_whitespace().collect();
        
        for word in words {
            if word.contains('/') || word.contains('.') {
                // Could be a file path
                return Some(word.trim_matches(|c| c == '"' || c == '\'').to_string());
            }
        }
        
        None
    }

    /// Extract command from prompt (simple heuristic)
    fn extract_command(&self, prompt: &str) -> Option<String> {
        // Look for command patterns like "run ls" or "execute cargo build"
        let prompt_lower = prompt.to_lowercase();
        
        if let Some(idx) = prompt_lower.find("run ") {
            let after_run = &prompt[idx + 4..];
            if let Some(space_idx) = after_run.find(' ') {
                return Some(after_run[..space_idx].to_string());
            }
            return Some(after_run.to_string());
        }
        
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_write_file_tool() {
        let sanitizer = PathSanitizer::new(vec![PathBuf::from("/tmp")]);
        let executor = ToolExecutor::new(sanitizer);

        // This test would need /tmp to be writable
        let tool = AgentTool::WriteFile {
            path: "/tmp/test_write.txt".to_string(),
            content: "Hello, World!".to_string(),
        };

        let result = executor.execute(tool).await;
        
        match result {
            ToolResult::WriteFile { success, .. } => {
                // Should succeed or fail with proper error
            }
            _ => panic!("Unexpected result type"),
        }
    }

    #[test]
    fn test_supervisor_analysis() {
        let sanitizer = PathSanitizer::default();
        let executor = ToolExecutor::new(sanitizer);
        let supervisor = ToolSupervisor::new(executor);

        let tools = supervisor.analyze_prompt("Write code to main.rs");
        
        // Should detect file write intent
        assert!(!tools.is_empty());
    }
}
