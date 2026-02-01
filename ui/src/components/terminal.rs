//! Embedded Terminal Component using portable-pty
//! Spawns a system shell and streams output to a Dioxus Signal
//!
//! # Resource Safety
//! Uses static `AtomicBool` to ensure PTY is spawned exactly once per process.
//! This prevents resource leaks from component re-renders.

use dioxus::prelude::*;
use portable_pty::{native_pty_system, CommandBuilder, PtySize};
use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tokio::task::spawn_blocking;

/// Static flag ensures PTY spawns exactly once per process
/// Component re-renders cannot trigger duplicate spawns
static PTY_SPAWNED: AtomicBool = AtomicBool::new(false);

/// Terminal Component with PTY integration
#[component]
pub fn Terminal() -> Element {
    let output = use_signal(|| String::from("Legacy Terminal v1.0\n\nInitializing terminal...\n\n"));
    let is_connected = use_signal(|| false);

    // Only spawn if not already spawned
    // AtomicBool check happens before use_hook closure runs
    if !PTY_SPAWNED.swap(true, Ordering::SeqCst) {
        let mut output_sig = output;
        let mut is_connected_sig = is_connected;

        spawn(async move {
            let pty_system = native_pty_system();
            let pty_size = PtySize {
                rows: 24,
                cols: 80,
                pixel_width: 0,
                pixel_height: 0,
            };

            let pair = pty_system.openpty(pty_size).expect("Failed to open PTY");

            // Spawn shell
            let cmd = if cfg!(windows) {
                CommandBuilder::new("cmd.exe")
            } else {
                CommandBuilder::new("bash")
            };

            let _child = pair.slave.spawn_command(cmd).expect("Failed to spawn child");
            let reader = Arc::new(Mutex::new(pair.master.try_clone_reader().expect("Failed to get reader")));

            is_connected_sig.set(true);
            output_sig.with_mut(|o| o.push_str("✓ Terminal ready.\n\n$ "));

            // Read loop
            loop {
                let reader_clone = reader.clone();
                let mut output_sig = output_sig;

                let n = spawn_blocking(move || {
                    let mut r = reader_clone.lock().unwrap();
                    let mut buf = [0u8; 1024];
                    let bytes = r.read(&mut buf).unwrap_or(0);
                    (bytes, buf)
                }).await
                .expect("Read task failed");

                if n.0 == 0 {
                    output_sig.with_mut(|o| o.push_str("\n⚠ Shell exited.\n"));
                    break;
                }

                let text = String::from_utf8_lossy(n.1[..n.0].as_ref());
                output_sig.with_mut(|o| o.push_str(&text));
            }

            is_connected_sig.set(false);
        });
    }

    rsx! {
        div { class: "flex flex-col h-full bg-black",
            // Terminal Header
            header { class: "flex items-center justify-between px-3 py-2 bg-gray-800 border-b border-gray-700",
                div { class: "flex items-center gap-2",
                    span { class: "w-3 h-3 rounded-full bg-red-500" }
                    span { class: "w-3 h-3 rounded-full bg-yellow-500" }
                    span { class: "w-3 h-3 rounded-full bg-green-500" }
                }
                span { class: "text-xs text-gray-400 font-mono",
                    if *is_connected.read() { "bash — running" }
                    else { "bash — stopped" }
                }
            }

            // Terminal Output
            div {
                class: "flex-1 font-mono text-xs text-green-400 whitespace-pre-wrap overflow-y-auto p-3 leading-relaxed",
                style: "font-family: 'SF Mono', 'Monaco', 'Inconsolata', 'Fira Code', monospace;",
                "{output.read()}"
            }
        }
    }
}
