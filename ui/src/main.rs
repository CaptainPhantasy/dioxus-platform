//! Dioxus Desktop Application Entry Point.

fn main() {
    // Launch the desktop app with explicit platform configuration
    dioxus::LaunchBuilder::desktop()
        .with_cfg(dioxus::desktop::Config::default().with_custom_head(r#"
            <style>
                * { margin: 0; padding: 0; box-sizing: border-box; }
                html, body { 
                    width: 100%; 
                    height: 100%; 
                    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, sans-serif;
                }
            </style>
        "#.to_string()))
        .launch(ui::App);
}
