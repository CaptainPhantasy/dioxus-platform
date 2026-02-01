//! Dioxus Desktop Application Entry Point.

fn main() {
    // Boot marker for automated verification
    eprintln!("APP_BOOT_OK: Legacy AI UI initializing");

    // Launch the desktop app with assets and custom platform configuration
    dioxus::LaunchBuilder::desktop()
        .with_cfg(dioxus::desktop::Config::default().with_custom_head(format!(
            r#"
            <style>
                /* Base reset */
                * {{ margin: 0; padding: 0; box-sizing: border-box; }}
                html, body {{ width: 100%; height: 100%; }}
                /* Full app styles */
                {}
            </style>
            "#,
            ui::app::APP_CSS.as_str()
        )))
        .launch(ui::App);
}
