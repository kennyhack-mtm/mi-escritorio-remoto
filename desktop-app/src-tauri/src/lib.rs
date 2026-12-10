mod auth;
mod capture;
mod host;
mod input;
mod protocol;

use rand::Rng;

#[tauri::command]
async fn start_host_mode(
    server_ip: String,
    turn_user: String,
    turn_pass: String,
    session_pass: String,
) -> Result<String, String> {
    let mut rng = rand::thread_rng();
    let device_id = format!(
        "{:03}-{:03}-{:03}",
        rng.gen_range(100..999),
        rng.gen_range(100..999),
        rng.gen_range(100..999)
    );

    let id_clone = device_id.clone();
    tokio::spawn(async move {
        if let Err(e) = host::run_host(id_clone, server_ip, turn_user, turn_pass, session_pass).await {
            eprintln!("Error en Host: {}", e);
        }
    });

    Ok(device_id)
}

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![start_host_mode])
        .run(tauri::generate_context!())
        .expect("Error ejecutando la aplicación Tauri");
}
