mod commands;
mod db;
mod models;
mod repository;
mod services;

use db::DbConn;
use std::path::PathBuf;
use tauri::{App, Manager, UriSchemeContext};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .register_uri_scheme_protocol("agent", handle_agent_request)
        .setup(app_setup)
        .invoke_handler(tauri::generate_handler![
            // User
            commands::user::get_user,
            commands::user::update_user,
            // Session
            commands::session::get_sessions,
            commands::session::get_session,
            commands::session::create_session,
            commands::session::update_session,
            commands::session::update_session_model,
            commands::session::delete_session,
            // Message
            commands::message::get_messages,
            commands::message::send_message,
            commands::message::delete_messages_from,
            // Agent
            commands::agent::get_agents,
            commands::agent::get_agent,
            commands::agent::create_agent,
            commands::agent::import_agent,
            commands::agent::import_agent_from_remote,
            commands::agent::update_agent,
            commands::agent::remove_agent,
            // Model
            commands::model::get_model_providers,
            commands::model::get_models_by_provider,
            commands::model::add_custom_provider,
            commands::model::update_provider_api_key,
            commands::model::delete_provider,
            commands::model::load_preset_models,
            // Chat
            commands::chat::stream_chat,
            // Attachment
            commands::attachment::save_attachment,
            // Workspace
            commands::workspace::list_workspace_files,
            commands::workspace::read_workspace_file,
            commands::workspace::write_workspace_file,
            commands::workspace::create_workspace_item,
            commands::workspace::delete_workspace_item,
            commands::workspace::rename_workspace_item,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn app_setup(app: &mut App<tauri::Wry>) -> Result<(), Box<dyn std::error::Error>> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .expect("Failed to get app data dir");

    let db_conn = DbConn::new(&app_data_dir).expect("Failed to initialize database");
    app.manage(db_conn);

    // Load preset models on first run
    let db = app.state::<DbConn>();
    let preset_json = include_str!("../resources/preset_models.json");
    if let Err(e) = commands::model::load_preset_models(db.clone(), preset_json.to_string()) {
        eprintln!("Failed to load preset models: {}", e);
    }

    Ok(())
}

fn handle_agent_request(
    ctx: UriSchemeContext<'_, tauri::Wry>,
    request: http::Request<Vec<u8>>,
) -> http::Response<Vec<u8>> {
    // URL format: agent://localhost/{agent_id}/{path}
    let uri = request.uri();
    let full_path = uri.path(); // e.g. /travel-agent/pages/index.html

    // Split into agent_id and relative path
    let trimmed = full_path.trim_start_matches('/');
    let (agent_id, rel_path) = match trimmed.find('/') {
        Some(pos) => (&trimmed[..pos], &trimmed[pos + 1..]),
        None => (trimmed, ""),
    };

    // Look up agent in database to get workspace dir
    let agent_dir = {
        let app_handle = ctx.app_handle();
        let db = match app_handle.try_state::<DbConn>() {
            Some(db) => db,
            None => {
                return http::Response::builder()
                    .status(500)
                    .body(b"Database not available".to_vec())
                    .unwrap();
            }
        };
        let conn = match db.0.lock() {
            Ok(c) => c,
            Err(_) => {
                return http::Response::builder()
                    .status(500)
                    .body(b"Lock error".to_vec())
                    .unwrap();
            }
        };
        match crate::repository::agent_repo::get_agent(&conn, agent_id) {
            Ok(agent) => PathBuf::from(&agent.agent_dir),
            Err(_) => {
                return http::Response::builder()
                    .status(404)
                    .body(b"Agent not found".to_vec())
                    .unwrap();
            }
        }
    };

    // Security: ensure the resolved path is under the agent's workspace
    let file_path = if rel_path.is_empty() {
        agent_dir.clone()
    } else {
        agent_dir.join(rel_path)
    };

    if !file_path.starts_with(&agent_dir) {
        return http::Response::builder()
            .status(403)
            .body(b"Forbidden".to_vec())
            .unwrap();
    }

    if !file_path.exists() {
        return http::Response::builder()
            .status(404)
            .body(b"Not Found".to_vec())
            .unwrap();
    }

    // Serve directory as index.html
    let serve_path = if file_path.is_dir() {
        file_path.join("index.html")
    } else {
        file_path
    };

    match std::fs::read(&serve_path) {
        Ok(content) => {
            let ext = serve_path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("");
            let mime = mime_from_ext(ext);

            http::Response::builder()
                .status(200)
                .header("Content-Type", mime)
                .header("Access-Control-Allow-Origin", "*")
                .body(content)
                .unwrap()
        }
        Err(_) => http::Response::builder()
            .status(404)
            .body(b"Not Found".to_vec())
            .unwrap(),
    }
}

fn mime_from_ext(ext: &str) -> &'static str {
    match ext {
        "html" | "htm" => "text/html",
        "css" => "text/css",
        "js" | "mjs" => "application/javascript",
        "json" => "application/json",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "webp" => "image/webp",
        "mp3" => "audio/mpeg",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "wasm" => "application/wasm",
        "txt" => "text/plain",
        _ => "application/octet-stream",
    }
}
