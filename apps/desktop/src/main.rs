//! Windows shell for the typing screen in `apps/web`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{WebviewUrl, WebviewWindowBuilder};

/// A reload would throw away a running test, so the browser's shortcuts for
/// it (and for printing and searching the page) do nothing here.
const BLOCK_BROWSER_KEYS: &str = r"
addEventListener('keydown', (event) => {
  const ctrl = event.ctrlKey && !event.altKey && ['KeyR', 'KeyP', 'KeyF', 'KeyG'].includes(event.code);
  if (ctrl || ['F3', 'F5', 'F7'].includes(event.key)) event.preventDefault();
}, true);
addEventListener('contextmenu', (event) => event.preventDefault());
";

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("Exam Typing Test")
                .inner_size(1100.0, 780.0)
                .min_inner_size(420.0, 560.0)
                .center()
                .initialization_script(BLOCK_BROWSER_KEYS)
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("the app window could not be opened");
}
