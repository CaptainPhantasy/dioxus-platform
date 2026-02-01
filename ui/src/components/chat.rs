//! Chat Component - LLM Interface with SSE Streaming

use dioxus::prelude::*;
use dioxus_core::Task;
use serde_json::Value;

// === SERVER CONFIGURATION ===
const DEFAULT_SERVER_URL: &str = "http://localhost:8080";

fn server_url() -> String {
    std::env::var("LEGACY_AI_SERVER_URL")
        .unwrap_or_else(|_| DEFAULT_SERVER_URL.to_string())
}

fn inference_endpoint() -> String {
    format!("{}/inference/stream", server_url())
}

// === CHAT MESSAGE MODEL ===
#[derive(Debug, Clone, PartialEq)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
    pub timestamp: String,
}

// === MAIN CHAT COMPONENT ===
#[component]
pub fn ChatContent() -> Element {
    // State
    let messages = use_signal(|| vec![
        ChatMessage {
            role: "assistant".to_string(),
            content: "Hello! I'm Legacy AI, powered by Gemma 3 running locally on your Mac. How can I help you today?".to_string(),
            timestamp: chrono::Utc::now().to_rfc3339(),
        }
    ]);
    let mut input = use_signal(|| String::new());
    let is_loading = use_signal(|| false);
    let current_response = use_signal(|| String::new());
    let error_message = use_signal(|| Option::<String>::None);
    let current_task = use_signal(|| Option::<Task>::None);

    // Status text
    let server_addr = server_url();
    let status_text = if *is_loading.read() {
        format!("🔄 Connected to {}", server_addr)
    } else {
        format!("✅ Ready - Server on {}", server_addr)
    };

    rsx! {
        div { class: "chat-container",
            // Chat Header
            div { class: "chat-header",
                h2 { "LEGACY AI CHAT" }
                p { class: "chat-status", "{status_text}" }
            }

            // Messages Area
            div { class: "chat-messages", id: "chat-messages",
                // Render messages
                for (_idx, msg) in messages.read().iter().enumerate() {
                    div {
                        class: if msg.role == "user" {
                            "chat-message chat-message-user"
                        } else {
                            "chat-message chat-message-assistant"
                        },
                        div { class: "chat-message-role", "{msg.role.to_uppercase()}" }
                        div { class: "chat-message-content", "{msg.content}" }
                        div { class: "chat-message-time",
                            "{format_timestamp(&msg.timestamp)}"
                        }
                    }
                }

                // Streaming response preview
                if !current_response.read().is_empty() {
                    div { class: "chat-message chat-message-assistant",
                        div { class: "chat-message-role", "ASSISTANT" }
                        div { class: "chat-message-content",
                            "{current_response.read()}"
                            span { class: "cursor", "▋" }
                        }
                    }
                }

                // Error display
                if let Some(error) = error_message.read().as_ref() {
                    div { class: "chat-error", "⚠️ {error}" }
                }
            }

            // Input Area
            div { class: "chat-input-container",
                textarea {
                    class: "chat-input",
                    placeholder: "Ask Gemma anything...",
                    rows: "1",
                    value: "{input}",
                    oninput: move |e| input.set(e.value()),
                    disabled: *is_loading.read(),
                    onkeydown: move |e| {
                        if e.key() == Key::Enter {
                            // Send message on Enter
                            send_message(
                                messages,
                                input,
                                is_loading,
                                current_response,
                                error_message,
                                current_task,
                            );
                        }
                    }
                }
                button {
                    class: "chat-send-button",
                    disabled: *is_loading.read() || input.read().trim().is_empty(),
                    onclick: move |_| {
                        send_message(
                            messages,
                            input,
                            is_loading,
                            current_response,
                            error_message,
                            current_task,
                        );
                    },
                    if *is_loading.read() {
                        "..."
                    } else {
                        "Send"
                    }
                }
            }
        }
    }
}

// === MESSAGE SENDING LOGIC ===
#[allow(clippy::too_many_arguments)]
fn send_message(
    mut messages: Signal<Vec<ChatMessage>>,
    mut input: Signal<String>,
    mut is_loading: Signal<bool>,
    mut current_response: Signal<String>,
    mut error_message: Signal<Option<String>>,
    mut current_task: Signal<Option<Task>>,
) {
    // Cancel any ongoing request
    if let Some(task) = current_task.take() {
        task.cancel();
    }

    let user_message = input.read().clone();
    if user_message.trim().is_empty() {
        return;
    }

    // Clear error
    error_message.set(None);

    // Add user message
    messages.with_mut(|msgs| {
        msgs.push(ChatMessage {
            role: "user".to_string(),
            content: user_message.clone(),
            timestamp: chrono::Utc::now().to_rfc3339(),
        });
    });

    // Clear input
    input.set(String::new());

    // Set loading state
    is_loading.set(true);
    current_response.set(String::new());

    let endpoint = inference_endpoint();

    // Spawn SSE request
    let task = dioxus::prelude::spawn(async move {
        let client = reqwest::Client::new();
        let response = client
            .post(&endpoint)
            .json(&serde_json::json!({
                "prompt": user_message,
                "max_tokens": 500
            }))
            .send()
            .await;

        match response {
            Ok(resp) if resp.status().is_success() => {
                let mut stream = resp.bytes_stream();
                let mut buffer = String::new();

                use futures::StreamExt;
                while let Some(chunk_result) = stream.next().await {
                    match chunk_result {
                        Ok(chunk) => {
                            if let Ok(text) = String::from_utf8(chunk.to_vec()) {
                                for line in text.lines() {
                                    if line.starts_with("data:") {
                                        let json_str = line.trim_start_matches("data:");
                                        if let Ok(data) = serde_json::from_str::<Value>(json_str) {
                                            if let Some(token) = data.get("token").and_then(|v| v.as_str()) {
                                                buffer.push_str(token);
                                                current_response.set(buffer.clone());
                                            }
                                            if data.get("finished").and_then(|v| v.as_bool()).unwrap_or(false) {
                                                is_loading.set(false);
                                                let final_buffer = buffer.clone();
                                                messages.with_mut(|msgs| {
                                                    msgs.push(ChatMessage {
                                                        role: "assistant".to_string(),
                                                        content: final_buffer,
                                                        timestamp: chrono::Utc::now().to_rfc3339(),
                                                    });
                                                });
                                                current_response.set(String::new());
                                                return;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        Err(e) => {
                            is_loading.set(false);
                            error_message.set(Some(format!("Stream error: {}", e)));
                            return;
                        }
                    }
                }

                // Fallback
                if !buffer.is_empty() {
                    is_loading.set(false);
                    let final_buffer = buffer.clone();
                    messages.with_mut(|msgs| {
                        msgs.push(ChatMessage {
                            role: "assistant".to_string(),
                            content: final_buffer,
                            timestamp: chrono::Utc::now().to_rfc3339(),
                        });
                    });
                    current_response.set(String::new());
                }
            }
            Ok(resp) => {
                let status = resp.status();
                is_loading.set(false);
                error_message.set(Some(format!("Server error: {}", status)));
            }
            Err(e) => {
                is_loading.set(false);
                error_message.set(Some(format!("Connection failed: {}. Server on {}", e, endpoint)));
            }
        }
    });

    current_task.set(Some(task));
}

// === UTILITIES ===
fn format_timestamp(timestamp: &str) -> String {
    // Parse ISO timestamp and format as readable time
    timestamp.parse::<chrono::DateTime<chrono::Utc>>()
        .map(|dt| dt.format("%H:%M").to_string())
        .unwrap_or_else(|_| timestamp.to_string())
}
