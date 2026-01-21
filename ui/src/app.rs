//! Main App component with Dioxus 0.7.

use dioxus::prelude::*;
use shared::AppState;

pub use crate::components::chat::ChatContent;

/// Application routes
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Home,
    About,
    Settings,
    Chat,
}

impl Route {
    pub fn display_name(&self) -> &'static str {
        match self {
            Route::Home => "Home",
            Route::About => "About",
            Route::Settings => "Settings",
            Route::Chat => "AI Chat",
        }
    }
}

/// Main application component with hooks
#[component]
pub fn App() -> Element {
    let mut current_route = use_signal(|| Route::Home);
    let app_state = use_signal(AppState::new);
    let counter = use_signal(|| 0);

    rsx! {
        div { class: "app-container", style: "{get_css()}",

            // Header with navigation
            header { class: "header",
                div { class: "header-content",
                    h1 { class: "app-title", "Dioxus App" }
                    nav {
                        ul { class: "nav-list",
                            // Home button
                            li {
                                button {
                                    class: if *current_route.read() == Route::Home {
                                        "nav-button nav-button-active"
                                    } else {
                                        "nav-button"
                                    },
                                    onclick: move |_| { current_route.set(Route::Home); },
                                    "Home"
                                }
                            }
                            // About button
                            li {
                                button {
                                    class: if *current_route.read() == Route::About {
                                        "nav-button nav-button-active"
                                    } else {
                                        "nav-button"
                                    },
                                    onclick: move |_| { current_route.set(Route::About); },
                                    "About"
                                }
                            }
                            // Settings button
                            li {
                                button {
                                    class: if *current_route.read() == Route::Settings {
                                        "nav-button nav-button-active"
                                    } else {
                                        "nav-button"
                                    },
                                    onclick: move |_| { current_route.set(Route::Settings); },
                                    "Settings"
                                }
                            }
                            // Chat button
                            li {
                                button {
                                    class: if *current_route.read() == Route::Chat {
                                        "nav-button nav-button-active"
                                    } else {
                                        "nav-button"
                                    },
                                    onclick: move |_| { current_route.set(Route::Chat); },
                                    "AI Chat"
                                }
                            }
                        }
                    }
                }
            }

            // Main content
            main { class: "main-content",
                match *current_route.read() {
                    Route::Home => rsx! {
                        HomeContent { counter, app_state }
                    },
                    Route::About => rsx! {
                        AboutContent {}
                    },
                    Route::Settings => rsx! {
                        SettingsContent { app_state }
                    },
                    Route::Chat => rsx! {
                        ChatContent {}
                    },
                }
            }

            // Footer
            footer { class: "footer",
                p { "Built with Dioxus 0.7 and Rust" }
                p { "2024" }
            }
        }
    }
}

/// Home page content
#[component]
pub fn HomeContent(
    counter: Signal<usize>,
    app_state: Signal<AppState>,
) -> Element {
    rsx! {
        div { class: "content",
            h1 { "Welcome to Dioxus!" }
            p { "This is a desktop application built with Dioxus 0.7 and Rust." }

            div { class: "demo-section",
                h2 { "Counter Demo (Hooks)" }
                p { "Count: {counter}" }
                button {
                    class: "demo-button",
                    onclick: move |_| {
                        counter += 1;
                    },
                    "Increment"
                }
                button {
                    class: "demo-button",
                    onclick: move |_| {
                        counter.set(0);
                    },
                    "Reset"
                }
            }

            div { class: "demo-section",
                h2 { "Shared State Demo" }
                p { "From shared crate: {app_state.read().get_data()}" }
                button {
                    class: "demo-button",
                    onclick: move |_| {
                        app_state.write().update_data("Updated from UI!".to_string());
                    },
                    "Update State"
                }
            }
        }
    }
}

/// About page content
#[component]
pub fn AboutContent() -> Element {
    rsx! {
        div { class: "content",
            h1 { "About" }
            p { "This is a Dioxus 0.7 desktop application demonstrating:" }
            ul {
                li { "Workspace structure with multiple crates" }
                li { "Hooks-based state management" }
                li { "Route-based navigation" }
                li { "Shared business logic crate" }
            }
        }
    }
}

/// Settings page content
#[component]
pub fn SettingsContent(app_state: Signal<AppState>) -> Element {
    let mut input_value = use_signal(|| app_state.read().get_data().to_string());

    rsx! {
        div { class: "content",
            h1 { "Settings" }
            div { class: "demo-section",
                h2 { "App State Configuration" }
                input {
                    class: "settings-input",
                    value: "{input_value}",
                    oninput: move |event| {
                        input_value.set(event.value());
                    }
                }
                button {
                    class: "demo-button",
                    onclick: move |_| {
                        app_state.write().update_data(input_value.read().clone());
                    },
                    "Save"
                }
            }
        }
    }
}

/// Get global CSS styles - Dark Industrial Theme (Zinc-950/Orange-500)
fn get_css() -> String {
    r#"
        .app-container {
            display: flex;
            flex-direction: column;
            min-height: 100vh;
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, sans-serif;
            background: #09090b;
            color: #d4d4d8;
        }
        .main-content {
            flex: 1;
            padding: 2rem;
            max-width: 1200px;
            margin: 0 auto;
            width: 100%;
        }
        .header {
            background: #18181b;
            border-bottom: 1px solid #27272a;
            color: #fafafa;
            padding: 1rem 2rem;
            box-shadow: 0 4px 6px -1px rgba(0, 0, 0, 0.5);
        }
        .header-content {
            display: flex;
            justify-content: space-between;
            align-items: center;
            max-width: 1200px;
            margin: 0 auto;
        }
        .app-title {
            font-size: 1.5rem;
            margin: 0;
            font-weight: 700;
            color: #f97316;
        }
        .nav-list {
            display: flex;
            list-style: none;
            gap: 0.5rem;
            margin: 0;
            padding: 0;
        }
        .nav-button {
            background: #27272a;
            border: 1px solid #3f3f46;
            color: #a1a1aa;
            padding: 0.5rem 1rem;
            cursor: pointer;
            border-radius: 6px;
            font-size: 0.9rem;
            font-weight: 500;
            transition: all 0.2s;
        }
        .nav-button:hover {
            background: #3f3f46;
            color: #fafafa;
        }
        .nav-button-active {
            background: #f97316;
            border-color: #f97316;
            color: #fafafa;
        }
        .footer {
            background: #18181b;
            border-top: 1px solid #27272a;
            color: #71717a;
            padding: 1.5rem 2rem;
            text-align: center;
        }
        .footer p {
            margin: 0.25rem 0;
            font-size: 0.85rem;
        }
        .demo-section {
            margin-top: 2rem;
            padding: 1.5rem;
            background: #18181b;
            border: 1px solid #27272a;
            border-radius: 8px;
            box-shadow: 0 4px 6px -1px rgba(0, 0, 0, 0.5);
        }
        .demo-section h2 {
            color: #f97316;
            margin-top: 0;
            font-size: 1.25rem;
            font-weight: 600;
        }
        .demo-button {
            padding: 0.5rem 1rem;
            margin-right: 0.5rem;
            background: #f97316;
            color: #fafafa;
            border: none;
            border-radius: 6px;
            cursor: pointer;
            font-size: 0.9rem;
            font-weight: 500;
            transition: background 0.2s;
        }
        .demo-button:hover {
            background: #ea580c;
        }
        .content {
            width: 100%;
        }
        .content h1 {
            color: #fafafa;
            font-size: 2rem;
            font-weight: 700;
            margin-bottom: 0.5rem;
        }
        .content p {
            color: #a1a1aa;
            line-height: 1.6;
        }
        .content ul {
            color: #a1a1aa;
        }
        .content li {
            margin-bottom: 0.5rem;
        }
        .settings-input {
            padding: 0.5rem;
            border: 1px solid #3f3f46;
            border-radius: 6px;
            margin-right: 0.5rem;
            font-size: 0.9rem;
            min-width: 250px;
            background: #27272a;
            color: #fafafa;
        }
        .settings-input:focus {
            outline: none;
            border-color: #f97316;
            box-shadow: 0 0 0 2px rgba(249, 115, 22, 0.2);
        }

        /* Chat Styles - Dark Industrial */
        .chat-container {
            display: flex;
            flex-direction: column;
            height: calc(100vh - 200px);
            max-width: 900px;
            margin: 0 auto;
            background: #09090b;
            border: 1px solid #27272a;
            border-radius: 12px;
            overflow: hidden;
        }
        .chat-header {
            background: #18181b;
            border-bottom: 1px solid #27272a;
            padding: 1rem 1.5rem;
        }
        .chat-header h2 {
            margin: 0;
            color: #f97316;
            font-size: 1.25rem;
            font-weight: 600;
        }
        .chat-status {
            margin: 0.5rem 0 0 0;
            color: #71717a;
            font-size: 0.85rem;
        }
        .chat-messages {
            flex: 1;
            overflow-y: auto;
            padding: 1.5rem;
            display: flex;
            flex-direction: column;
            gap: 1rem;
        }
        .chat-message {
            padding: 1rem;
            border-radius: 8px;
            max-width: 80%;
        }
        .chat-message-user {
            background: #27272a;
            border: 1px solid #3f3f46;
            align-self: flex-end;
        }
        .chat-message-assistant {
            background: #18181b;
            border: 1px solid #27272a;
            align-self: flex-start;
        }
        .chat-message-streaming {
            border-color: #f97316;
            animation: pulse 2s cubic-bezier(0.4, 0, 0.6, 1) infinite;
        }
        @keyframes pulse {
            0%, 100% { opacity: 1; }
            50% { opacity: 0.8; }
        }
        .chat-message-role {
            font-size: 0.7rem;
            font-weight: 700;
            margin-bottom: 0.25rem;
            text-transform: uppercase;
            letter-spacing: 0.05em;
        }
        .chat-message-user .chat-message-role {
            color: #f97316;
        }
        .chat-message-assistant .chat-message-role {
            color: #71717a;
        }
        .chat-message-content {
            color: #d4d4d8;
            line-height: 1.5;
            white-space: pre-wrap;
            word-wrap: break-word;
        }
        .chat-message-time {
            font-size: 0.7rem;
            color: #52525b;
            margin-top: 0.5rem;
        }
        .cursor {
            display: inline-block;
            animation: blink 1s step-end infinite;
            color: #f97316;
        }
        @keyframes blink {
            0%, 50% { opacity: 1; }
            51%, 100% { opacity: 0; }
        }
        .chat-input-container {
            display: flex;
            gap: 0.5rem;
            padding: 1rem;
            background: #18181b;
            border-top: 1px solid #27272a;
        }
        .chat-input {
            flex: 1;
            padding: 0.75rem;
            border: 1px solid #3f3f46;
            border-radius: 8px;
            background: #27272a;
            color: #fafafa;
            font-family: inherit;
            font-size: 0.9rem;
            resize: none;
            min-height: 44px;
        }
        .chat-input:focus {
            outline: none;
            border-color: #f97316;
            box-shadow: 0 0 0 2px rgba(249, 115, 22, 0.2);
        }
        .chat-input::placeholder {
            color: #71717a;
        }
        .chat-send-button {
            padding: 0.75rem 1.5rem;
            background: #f97316;
            color: #fafafa;
            border: none;
            border-radius: 8px;
            cursor: pointer;
            font-weight: 600;
            font-size: 0.9rem;
            transition: background 0.2s;
            white-space: nowrap;
        }
        .chat-send-button:hover:not(:disabled) {
            background: #ea580c;
        }
        .chat-send-button:disabled {
            opacity: 0.5;
            cursor: not-allowed;
        }
        .chat-info {
            padding: 0.75rem;
            background: #09090b;
            border-top: 1px solid #27272a;
            text-align: center;
        }
        .chat-info p {
            margin: 0.25rem 0;
            color: #52525b;
            font-size: 0.75rem;
        }
        .chat-error {
            padding: 0.75rem;
            background: rgba(239, 68, 68, 0.1);
            border: 1px solid #7f1d1d;
            border-radius: 6px;
            color: #fca5a5;
            font-size: 0.85rem;
            text-align: center;
        }
    "#.to_string()
}
