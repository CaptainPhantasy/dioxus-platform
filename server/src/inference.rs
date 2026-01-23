//! Sidecar Pattern Inference Engine for Gemma 3
//! 
//! This module communicates with llama-server running on localhost:8081
//! instead of loading the model directly into Rust process memory.
//! 
//! Benefits:
//! - Decouples "Brain" (llama-server) from "Face" (Rust API)
//! - Avoids Rust FFI binding issues with Gemma 3 architecture
//! - Allows independent scaling of inference vs API layer
//! - Reduces Rust process memory footprint

use tokio::process::Command;
use tokio::io::{AsyncBufReadExt, BufReader};
use std::process::Stdio;
use anyhow::Result;
use tokio::sync::mpsc;
use tracing::{info, error, debug};

pub struct ModelManager {
    model_path: String,
}

/// Token event for SSE streaming
#[derive(Debug, Clone, serde::Serialize)]
pub struct TokenEvent {
    pub token: String,
    pub token_id: Option<u32>,
    pub finished: bool,
}

impl ModelManager {
    pub fn new(model_path: Option<String>) -> Result<Self> {
        let path = model_path.unwrap_or_else(|| "./google_gemma-3-12b-it-Q4_K_M.gguf".to_string());
        
        info!("🔗 CLI Wrapper Inference Engine initialized");
        info!("   Model: {}", path);
        info!("   Mode: llama-cli process spawning");
        
        Ok(Self {
            model_path: path,
        })
    }

    /// Format prompt with Gemma 3 chat template
    fn format_prompt(&self, prompt: &str) -> String {
        format!(
            "<start_of_turn>user\n{}<end_of_turn>\n<start_of_turn>model\n",
            prompt
        )
    }

    /// Generate with streaming support (returns channel receiver)
    pub async fn generate_stream(&self, req: InferenceRequest) -> Result<mpsc::Receiver<TokenEvent>, String> {
        let (tx, rx) = mpsc::channel(100);
        
        let formatted_prompt = self.format_prompt(&req.prompt);
        let model_path = self.model_path.clone();
        
        debug!("Spawning llama-cli process...");
        debug!("Prompt length: {} chars", formatted_prompt.len());

        tokio::spawn(async move {
            if let Err(e) = Self::spawn_llama_cli(model_path, formatted_prompt, tx).await {
                error!("Inference failed: {}", e);
            }
        });

        Ok(rx)
    }

    /// Spawn llama-cli process and stream output
    async fn spawn_llama_cli(
        model_path: String,
        prompt: String,
        tx: mpsc::Sender<TokenEvent>,
    ) -> Result<()> {
        let mut child = Command::new("./brain_src/build/bin/llama-cli")
            .arg("--model")
            .arg(&model_path)
            .arg("--prompt")
            .arg(&prompt)
            .arg("--n-predict")
            .arg("512")
            .arg("--ctx-size")
            .arg("32768")
            .arg("--n-gpu-layers")
            .arg("-1")
            .arg("--temp")
            .arg("0.7")
            .arg("--top-p")
            .arg("0.9")
            .arg("--top-k")
            .arg("40")
            .arg("--color")
            .arg("off")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| anyhow::anyhow!("Failed to spawn llama-cli: {}", e))?;

        let stdout = child.stdout.take()
            .ok_or_else(|| anyhow::anyhow!("Failed to capture stdout"))?;
        
        let stderr = child.stderr.take()
            .ok_or_else(|| anyhow::anyhow!("Failed to capture stderr"))?;

        // Process stderr in background (for logging)
        let mut stderr_reader = BufReader::new(stderr).lines();
        tokio::spawn(async move {
            while let Ok(Some(line)) = stderr_reader.next_line().await {
                debug!("llama-cli stderr: {}", line);
            }
        });

        // Stream stdout (this is where the tokens appear)
        let mut lines = BufReader::new(stdout).lines();
        let mut buffer = String::new();
        
        while let Some(line_result) = lines.next_line().await? {
            // llama-cli outputs tokens as they're generated
            // We need to distinguish between metadata and actual content
            if line_result.contains("[") && line_result.contains("]") {
                // This is likely metadata like "[ Prompt: 76.8 t/s | Generation: 13.1 t/s ]"
                continue;
            }
            
            // Skip empty lines and control characters
            let clean_line = line_result.trim();
            if clean_line.is_empty() || clean_line.starts_with(">") {
                continue;
            }
            
            // Accumulate content (llama-cli may output partial tokens)
            if !clean_line.chars().all(|c: char| c.is_ascii_control()) {
                buffer.push_str(clean_line);
                
                // Try to send accumulated buffer as a token
                if !buffer.is_empty() {
                    let _ = tx.send(TokenEvent {
                        token: buffer.clone(),
                        token_id: None,
                        finished: false,
                    }).await;
                    
                    buffer.clear();
                }
            }
        }
        
        // Wait for process to complete
        let status = child.wait().await
            .map_err(|e| anyhow::anyhow!("Failed to wait for process: {}", e))?;
        
        debug!("llama-cli exited with status: {}", status);
        
        // Send completion event
        let _ = tx.send(TokenEvent {
            token: String::new(),
            token_id: None,
            finished: true,
        }).await;

        Ok(())
    }

    /// Simple non-streaming generation
    pub async fn generate(&self, req: InferenceRequest) -> Result<String, String> {
        let mut rx = self.generate_stream(req).await?;
        
        let mut result = String::new();
        while let Some(event) = rx.recv().await {
            if !event.finished {
                result.push_str(&event.token);
            }
        }

        Ok(result)
    }
}

/// Inference request parameters
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InferenceRequest {
    pub prompt: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[allow(dead_code)]
pub struct InferenceResponse {
    pub text: String,
    pub prompt_tokens: usize,
    pub completion_tokens: usize,
    pub total_tokens: usize,
}
