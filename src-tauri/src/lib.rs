use tauri::{Emitter, Manager};

mod node;

struct AppData {
    rt: node::Runtime,
}

#[tauri::command]
fn emit_event(
    state: tauri::State<'_, std::sync::Mutex<AppData>>,
    id: u32,
    payload: &str,
) -> Result<(), String> {
    let state = state.lock().map_err(|e| e.to_string())?;
    state.rt.handle(id, &payload).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let rt = node::Runtime::init()?;
            let window = app.get_webview_window("main").ok_or("No main window")?;

            rt.register_event_handler(move |payload| {
                println!("Received event from Node.js: {}", payload);
                window
                    .emit_str("node-event", "Hello from Rust!".to_string())
                    .unwrap();
                // window.emit_str("node-event", payload.to_string()).unwrap();
                window
                    .eval(format!("console.log('Received from Node.js: {}')", payload))
                    .unwrap();
            });
            app.manage(std::sync::Mutex::new(AppData { rt }));
            Ok(())
        })
        .on_webview_event(|w, e| {
            let app = w.app_handle();
            let state = app.state::<std::sync::Mutex<AppData>>();
            println!("Webview event: {:?}", e);
            let res = state.lock().unwrap().rt.handle(0, "Hello!!");
            if let Err(e) = res {
                eprintln!("Error handling event: {}", e);
            }
        })
        .invoke_handler(tauri::generate_handler![emit_event])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
