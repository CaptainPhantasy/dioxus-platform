use dioxus::prelude::*;
use serde_json::Value;

/// Chat message - using use_signal, NOT use_state
#[derive(Debug, Clone, PartialEq)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
    pub timestamp: String,
}

/// Chat Content Component with SSE streaming
#[component]
pub fn ChatContent() -> Element {
    // All state uses use_signal (Dioxus v0.7.2 requirement)
    let mut messages = use_signal(|| vec![
        ChatMessage {
            role: "assistant".to_string(),
            content: "Hello! I'm the Legacy AI assistant powered by Metal-accelerated inference. How can I help you today?".to_string(),
            timestamp: chrono::Utc::now().to_rfc3339(),
        }
    ]);
    let mut input = use_signal(|| String::new());
    let mut is_loading = use_signal(|| false);
    let mut current_response = use_signal(|| String::new());
    let mut error_message = use_signal(|| Option::<String>::None);

    rsx! {
        div { class: "chat-container",
            // Chat header
            div { class: "chat-header",
                h2 { "Legacy AI - Metal Accelerated" }
                p { class: "chat-status",
                    if *is_loading.read() {
                        "🔄 Connected to localhost:3000"
                    } else {
                        "✅ Ready - Server on localhost:3000"
                    }
                }
            }

            // Messages area with Dark Industrial theme
            div { class: "chat-messages",
                // Render all messages using use_signal
                for (idx, msg) in messages.read().iter().enumerate() {
                    div {
                        class: if msg.role == "user" {
                            "chat-message chat-message-user"
                        } else {
                            "chat-message chat-message-assistant"
                        },
                        div { class: "chat-message-role", "{msg.role.to_uppercase()}" }
                        div { class: "chat-message-content", "{msg.content}" }
                        div { class: "chat-message-time", "{msg.timestamp}" }
                    }
                }

                // Show streaming response
                if !current_response.read().is_empty() {
                    div { class: "chat-message chat-message-assistant chat-message-streaming",
                        div { class: "chat-message-role", "ASSISTANT" }
                        div { class: "chat-message-content",
                            "{current_response.read()}"
                            span { class: "cursor", "▋" }
                        }
                    }
                }

                // Error display
                if let Some(error) = error_message.read().as_ref() {
                    div { class: "chat-error",
                        "⚠️ {error}"
                    }
                }
            }

            // Input area
            div { class: "chat-input-container",
                textarea {
                    class: "chat-input",
                    placeholder: "Type your message here...",
                    value: "{input}",
                    oninput: move |event: dioxus::prelude::Event<FormData>| {
                        input.set(event.value());
                    },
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
                        );
                    },
                    if *is_loading.read() {
                        "..."
                    } else {
                        "Send (Ctrl+Enter)"
                    }
                }
            }

            // Info footer
            div { class: "chat-info",
                p { "🚀 Powered by Candle + Metal (Apple Silicon M4)" }
                p { "📡 Server: http://localhost:3000/inference/stream" }
            }
        }
    }
}

/// Send message to the server with SSE streaming
#[allow(clippy::too_many_arguments)]
fn send_message(
    mut messages: Signal<Vec<ChatMessage>>,
    mut input: Signal<String>,
    mut is_loading: Signal<bool>,
    mut current_response: Signal<String>,
    mut error_message: Signal<Option<String>>,
) {
    // Get the user's message
    let user_message = input.read().clone();
    if user_message.trim().is_empty() {
        return;
    }

    // Clear error
    error_message.set(None);

    // Add user message to history
    let mut current_messages = messages.read().clone();
    current_messages.push(ChatMessage {
        role: "user".to_string(),
        content: user_message.clone(),
        timestamp: chrono::Utc::now().to_rfc3339(),
    });
    messages.set(current_messages);

    // Clear input
    input.set(String::new());

    // Set loading state
    is_loading.set(true);
    current_response.set(String::new());

    // --- FIX: Create Send-safe copies of state for async task ---
    // Use spawn_local for Dioxus UI updates (desktop app has async runtime)
    
    dioxus::prelude::spawn(async move {
        let client = reqwest::Client::new();
        let url = "http://localhost:3000/inference/stream";

        let response = client
            .post(url)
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
                                                let mut current_messages = messages.read().clone();
                                                current_messages.push(ChatMessage {
                                                    role: "assistant".to_string(),
                                                    content: buffer.clone(),
                                                    timestamp: chrono::Utc::now().to_rfc3339(),
                                                });
                                                messages.set(current_messages);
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
                
                // Fallback if stream ends without explicit finish
                if !buffer.is_empty() {
                    is_loading.set(false);
                    let mut current_messages = messages.read().clone();
                    current_messages.push(ChatMessage {
                        role: "assistant".to_string(),
                        content: buffer.clone(),
                        timestamp: chrono::Utc::now().to_rfc3339(),
                    });
                    messages.set(current_messages);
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
                error_message.set(Some(format!("Connection failed: {}. Make sure the server is running on localhost:3000", e)));
            }
        }
    });
}
