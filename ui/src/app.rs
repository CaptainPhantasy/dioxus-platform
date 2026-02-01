//! Legacy AI - Main Application
//! Split-pane layout: LLM Chat (left) + Terminal (right)

use dioxus::prelude::*;
use shared::AppState;
use once_cell::sync::Lazy;

pub use crate::components::chat::ChatContent;
pub use crate::components::terminal::Terminal;

/// Theme Colors
/// Primary Background: #121212 (bg-gray-900)
/// Accent Green (CTA): #3DDC84
/// Accent Blue (Highlights): #4F46E5

/// Main Application - Split Pane Layout with Hero
#[component]
pub fn App() -> Element {
    rsx! {
        // Root Container
        div { class: "flex flex-col h-screen bg-gray-900 text-gray-100 overflow-hidden",

            // === HERO SECTION ===
            div { class: "relative w-full h-64 overflow-hidden",
                // Background Image with Overlay
                div { class: "absolute inset-0 bg-cover bg-center",
                    style: "background-image: url('hero.jpg'); filter: brightness(0.4);"
                }

                // Hero Content
                div { class: "relative z-10 h-full flex flex-col items-center justify-center text-center px-6",
                    h1 { class: "text-5xl font-extrabold text-[#3DDC84] tracking-wider mb-2",
                        "LEGACY AI"
                    }
                    p { class: "text-xl text-gray-200 mb-4",
                        "Local LLM Inference • Metal Accelerated"
                    }
                    div { class: "flex items-center gap-2",
                        span { class: "w-2 h-2 rounded-full bg-green-500 animate-pulse" }
                        span { class: "text-sm text-gray-300 font-mono", "SYSTEM ONLINE" }
                    }
                }

                // Gradient fade at bottom
                div { class: "absolute bottom-0 left-0 right-0 h-16 bg-gradient-to-t from-gray-900 to-transparent" }
            }

            // === MAIN CONTENT AREA - SPLIT PANES ===
            div { class: "flex flex-1 overflow-hidden",

                // === LEFT PANE: LLM CHAT (3/4 width) ===
                div { class: "flex flex-col flex-grow w-3/4 border-r border-gray-800",
                    // Chat content
                    ChatContent {}
                }

                // === RIGHT PANE: EMBEDDED TERMINAL (1/4 width) ===
                div { class: "flex flex-col w-1/4 bg-black min-w-[300px] max-w-[500px]",
                    // Terminal Header
                    header { class: "flex items-center justify-between px-4 py-3 bg-gray-800 border-b border-[#4F46E5]",
                        div { class: "flex items-center gap-2",
                            // Traffic light buttons
                            span { class: "w-3 h-3 rounded-full bg-red-500" }
                            span { class: "w-3 h-3 rounded-full bg-yellow-500" }
                            span { class: "w-3 h-3 rounded-full bg-green-500" }
                        }
                        span { class: "text-xs text-[#3DDC84] font-semibold tracking-wide", "LEGACY TERMINAL" }
                    }

                    // Terminal Output Area
                    div { class: "flex-1 overflow-hidden",
                        Terminal {}
                    }
                }
            }
        }
    }
}

// === LEGACY ROUTES (kept for compatibility) ===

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

/// Home page content (legacy)
#[component]
pub fn HomeContent(
    counter: Signal<usize>,
    app_state: Signal<AppState>,
) -> Element {
    rsx! {
        div { class: "p-8",
            h2 { class: "text-3xl font-bold text-white mb-4", "Welcome to Legacy AI" }
            p { class: "text-gray-400 mb-6", "Local LLM inference powered by Gemma 3 on Apple Silicon." }

            div { class: "p-6 bg-gray-800 rounded-xl border border-gray-700",
                h3 { class: "text-xl font-semibold text-[#3DDC84] mb-4", "Quick Demo" }
                p { class: "text-gray-300 mb-4", "Counter: {counter}" }
                div { class: "flex gap-3",
                    button {
                        class: "px-4 py-2 bg-[#4F46E5] hover:bg-blue-600 text-white rounded-lg transition-colors",
                        onclick: move |_| counter += 1,
                        "Increment"
                    }
                    button {
                        class: "px-4 py-2 bg-gray-700 hover:bg-gray-600 text-white rounded-lg transition-colors",
                        onclick: move |_| counter.set(0),
                        "Reset"
                    }
                }
            }
        }
    }
}

/// About page content (legacy)
#[component]
pub fn AboutContent() -> Element {
    rsx! {
        div { class: "p-8",
            h2 { class: "text-3xl font-bold text-white mb-4", "About Legacy AI" }
            div { class: "space-y-4 text-gray-300",
                p { "Legacy AI is a local inference platform running Google's Gemma 3 (12B) on Apple Silicon M4 with Metal acceleration." }
                div { class: "p-4 bg-gray-800 rounded-lg border border-gray-700",
                    h3 { class: "text-lg font-semibold text-[#3DDC84] mb-2", "Tech Stack" }
                    ul { class: "list-disc list-inside space-y-1",
                        li { "Rust + Dioxus 0.7" }
                        li { "Axum web framework" }
                        li { "llama.cpp with Metal GPU" }
                        li { "Gemma 3 12B (Q4_K_M)" }
                    }
                }
            }
        }
    }
}

/// Settings page content (legacy)
#[component]
pub fn SettingsContent(app_state: Signal<AppState>) -> Element {
    let mut input_value = use_signal(|| app_state.read().get_data().to_string());

    rsx! {
        div { class: "p-8",
            h2 { class: "text-3xl font-bold text-white mb-4", "Settings" }
            div { class: "p-6 bg-gray-800 rounded-xl border border-gray-700",
                h3 { class: "text-lg font-semibold text-[#3DDC84] mb-4", "Configuration" }
                div { class: "space-y-4",
                    div {
                        label { class: "block text-sm text-gray-400 mb-2", "App State Data" }
                        input {
                            class: "w-full px-4 py-2 bg-gray-900 border border-gray-700 rounded-lg focus:outline-none focus:ring-2 focus:ring-[#4F46E5] text-white",
                            value: "{input_value}",
                            oninput: move |e| input_value.set(e.value())
                        }
                    }
                    button {
                        class: "mt-2 px-4 py-2 bg-[#3DDC84] hover:bg-green-500 text-gray-900 font-semibold rounded-lg transition-colors",
                        onclick: move |_| app_state.write().update_data(input_value.read().clone()),
                        "Save Settings"
                    }
                }
            }
        }
    }
}

/// Global CSS styles - Modern Theme with Accent Colors
pub static APP_CSS: Lazy<String> = Lazy::new(|| {
    r#"
        /* === BASE STYLES === */
        * { margin: 0; padding: 0; box-sizing: border-box; }
        html, body { width: 100%; height: 100%; overflow: hidden; }
        body {
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, sans-serif;
            background: #121212;
            color: #F3F4F6;
        }

        /* === SCROLLBAR CUSTOMIZATION === */
        ::-webkit-scrollbar { width: 8px; height: 8px; }
        ::-webkit-scrollbar-track { background: #1f2937; }
        ::-webkit-scrollbar-thumb { background: #4B5563; border-radius: 4px; }
        ::-webkit-scrollbar-thumb:hover { background: #6B7280; }

        /* === UTILITY CLASSES === */
        .h-screen { height: 100vh; }
        .flex { display: flex; }
        .flex-col { flex-direction: column; }
        .flex-row { flex-direction: row; }
        .flex-1 { flex: 1; }
        .flex-grow { flex-grow: 1; }
        .items-center { align-items: center; }
        .items-start { align-items: flex-start; }
        .items-end { align-items: flex-end; }
        .justify-between { justify-content: space-between; }
        .justify-center { justify-content: center; }
        .gap-2 { gap: 0.5rem; }
        .gap-3 { gap: 0.75rem; }
        .gap-4 { gap: 1rem; }
        .w-full { width: 100%; }
        .w-2\/4 { width: 50%; }
        .w-3\/4 { width: 75%; }
        .w-1\/4 { width: 25%; }
        .h-full { height: 100%; }
        .h-64 { height: 16rem; }
        .min-w-\[300px\] { min-width: 300px; }
        .max-w-\[500px\] { max-width: 500px; }
        .overflow-hidden { overflow: hidden; }
        .overflow-y-auto { overflow-y: auto; }
        .p-2 { padding: 0.5rem; }
        .p-3 { padding: 0.75rem; }
        .p-4 { padding: 1rem; }
        .p-6 { padding: 1.5rem; }
        .p-8 { padding: 2rem; }
        .px-3 { padding-left: 0.75rem; padding-right: 0.75rem; }
        .px-4 { padding-left: 1rem; padding-right: 1rem; }
        .px-6 { padding-left: 1.5rem; padding-right: 1.5rem; }
        .py-2 { padding-top: 0.5rem; padding-bottom: 0.5rem; }
        .py-3 { padding-top: 0.75rem; padding-bottom: 0.75rem; }
        .py-4 { padding-top: 1rem; padding-bottom: 1rem; }
        .mb-2 { margin-bottom: 0.5rem; }
        .mb-4 { margin-bottom: 1rem; }
        .mb-6 { margin-bottom: 1.5rem; }
        .mt-2 { margin-top: 0.5rem; }
        .space-y-1 > * + * { margin-top: 0.25rem; }
        .space-y-4 > * + * { margin-top: 1rem; }
        .border { border: 1px solid; }
        .border-b { border-bottom: 1px solid; }
        .border-r { border-right: 1px solid; }
        .border-l { border-left: 1px solid; }
        .border-t { border-top: 1px solid; }
        .border-gray-700 { border-color: #374151; }
        .border-gray-800 { border-color: #1f2937; }
        .border-\[\#4F46E5\] { border-color: #4F46E5; }
        .rounded { border-radius: 0.25rem; }
        .rounded-lg { border-radius: 0.5rem; }
        .rounded-xl { border-radius: 0.75rem; }
        .rounded-2xl { border-radius: 1rem; }
        .rounded-full { border-radius: 9999px; }
        .bg-black { background-color: #000000; }
        .bg-gray-800 { background-color: #1f2937; }
        .bg-gray-900 { background-color: #111827; }
        .bg-gray-900\/80 { background-color: rgba(17, 24, 39, 0.8); }
        .bg-gradient-to-t { background: linear-gradient(to top, #111827, transparent); }
        .bg-cover { background-size: cover; }
        .bg-center { background-position: center; }
        .relative { position: relative; }
        .absolute { position: absolute; }
        .inset-0 { top: 0; right: 0; bottom: 0; left: 0; }
        .z-10 { z-index: 10; }
        .text-white { color: #ffffff; }
        .text-gray-100 { color: #f3f4f6; }
        .text-gray-200 { color: #e5e7eb; }
        .text-gray-300 { color: #d1d5db; }
        .text-gray-300 { color: #d1d5db; }
        .text-gray-400 { color: #9ca3af; }
        .text-xs { font-size: 0.75rem; }
        .text-sm { font-size: 0.875rem; }
        .text-lg { font-size: 1.125rem; }
        .text-xl { font-size: 1.25rem; }
        .text-2xl { font-size: 1.5rem; }
        .text-3xl { font-size: 1.875rem; }
        .text-5xl { font-size: 3rem; }
        .font-semibold { font-weight: 600; }
        .font-bold { font-weight: 700; }
        .font-extrabold { font-weight: 800; }
        .font-mono { font-family: 'SF Mono', 'Monaco', 'Inconsolata', 'Fira Code', monospace; }
        .tracking-wider { letter-spacing: 0.05em; }
        .tracking-wide { letter-spacing: 0.025em; }
        .transition-colors { transition-property: color, background-color, border-color; }
        .transition-all { transition-property: all; }
        .duration-300 { transition-duration: 300ms; }
        .backdrop-blur-md { backdrop-filter: blur(12px); }
        .shadow-lg { box-shadow: 0 10px 15px -3px rgba(0, 0, 0, 0.5); }
        .z-10 { z-index: 10; }
        .sticky { position: sticky; }
        .top-0 { top: 0; }
        .animate-pulse { animation: pulse 2s cubic-bezier(0.4, 0, 0.6, 1) infinite; }
        .hover\:bg-gray-600:hover { background-color: #4b5563; }
        .hover\:bg-blue-500:hover { background-color: #3b82f6; }
        .hover\:bg-blue-600:hover { background-color: #2563eb; }
        .hover\:bg-green-500:hover { background-color: #22c55e; }
        .focus\:outline-none:focus { outline: none; }
        .focus\:ring-2:focus { box-shadow: 0 0 0 2px; }
        .focus\:ring-\[\#4F46E5\]:focus { box-shadow: 0 0 0 2px #4F46E5; }

        /* === ANIMATIONS === */
        @keyframes pulse {
            0%, 100% { opacity: 1; }
            50% { opacity: 0.5; }
        }
        @keyframes blink {
            0%, 50% { opacity: 1; }
            51%, 100% { opacity: 0; }
        }
        @keyframes fade-in-up {
            from {
                opacity: 0;
                transform: translateY(10px);
            }
            to {
                opacity: 1;
                transform: translateY(0);
            }
        }

        /* === MESSAGE ANIMATIONS === */
        .chat-message {
            animation: fade-in-up 0.3s ease-out;
        }

        /* === CUSTOM COLOR CLASSES === */
        .text-\[\#3DDC84\] { color: #3DDC84; }
        .bg-\[\#3DDC84\] { background-color: #3DDC84; }
        .text-\[\#4F46E5\] { background-color: #4F46E5; }
        .bg-\[\#4F46E5\] { background-color: #4F46E5; }
        .border-\[\#4F46E5\] { border-color: #4F46E5; }

        /* === CHAT SPECIFIC === */
        .chat-container {
            display: flex;
            flex-direction: column;
            height: 100%;
            max-width: 100%;
            background: #121212;
        }
        .chat-header {
            padding: 1rem 1.5rem;
            border-bottom: 1px solid #1f2937;
            background: #1f2937;
        }
        .chat-header h2 {
            font-size: 1.25rem;
            font-weight: 700;
            color: #3DDC84;
            margin: 0;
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
            border-radius: 1rem;
            max-width: 80%;
            word-wrap: break-word;
        }
        .chat-message-user {
            background: #4F46E5;
            align-self: flex-end;
            border-bottom-right-radius: 0.25rem;
        }
        .chat-message-assistant {
            background: #1f2937;
            align-self: flex-start;
            border-bottom-left-radius: 0.25rem;
        }
        .chat-message-role {
            font-size: 0.7rem;
            font-weight: 700;
            margin-bottom: 0.25rem;
            text-transform: uppercase;
            letter-spacing: 0.05em;
        }
        .chat-message-user .chat-message-role { color: rgba(255,255,255,0.7); }
        .chat-message-assistant .chat-message-role { color: #3DDC84; }
        .chat-message-content {
            color: #f3f4f6;
            line-height: 1.5;
            white-space: pre-wrap;
        }
        .chat-message-time {
            font-size: 0.65rem;
            color: #9ca3af;
            margin-top: 0.5rem;
        }
        .chat-input-container {
            display: flex;
            gap: 0.5rem;
            padding: 1rem;
            background: #1f2937;
            border-top: 1px solid #374151;
        }
        .chat-input {
            flex: 1;
            padding: 0.75rem 1rem;
            border-radius: 1rem;
            background: #111827;
            border: 1px solid #374151;
            color: #f3f4f6;
            font-family: inherit;
            font-size: 0.9rem;
            resize: none;
            min-height: 48px;
            max-height: 200px;
        }
        .chat-input:focus {
            outline: none;
            border-color: #4F46E5;
            box-shadow: 0 0 0 2px rgba(79, 70, 229, 0.2);
        }
        .chat-send-button {
            padding: 0.75rem 1.5rem;
            background: #3DDC84;
            color: #111827;
            border: none;
            border-radius: 1rem;
            font-weight: 600;
            font-size: 0.9rem;
            cursor: pointer;
            transition: background 0.2s;
        }
        .chat-send-button:hover:not(:disabled) {
            background: #22c55e;
        }
        .chat-send-button:disabled {
            opacity: 0.5;
            cursor: not-allowed;
        }
        .cursor {
            display: inline-block;
            animation: blink 1s step-end infinite;
            color: #3DDC84;
        }
        .chat-status {
            margin: 0.5rem 0 0 0;
            font-size: 0.75rem;
            color: #9ca3af;
        }
        .chat-error {
            padding: 0.75rem;
            background: rgba(239, 68, 68, 0.1);
            border: 1px solid #991b1b;
            border-radius: 0.5rem;
            color: #fca5a5;
            font-size: 0.85rem;
            text-align: center;
            margin: 0.5rem 0;
        }

        /* === TERMINAL SPECIFIC === */
        .terminal-output {
            font-family: 'SF Mono', 'Menlo', 'Monaco', 'Consolas', 'Courier New', monospace;
            font-size: 12px;
            line-height: 1.4;
            color: #3DDC84;
        }
    "#.to_string()
});
