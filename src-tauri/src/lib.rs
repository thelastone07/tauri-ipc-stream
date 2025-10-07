// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

pub type Result<T> = std::result::Result<T, String>;

#[tauri::command]
async fn send_chunks(
    window: tauri::Window,
    request: tauri::ipc::Request<'_>,
) -> crate::Result<tauri::ipc::Response> {
    use std::time::Instant;

    // Extract parameters from headers
    let chunk_count = request
        .headers()
        .get("chunk_count")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(5);

    let chunk_size = request
        .headers()
        .get("chunk_size")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(1_000_000);

    let start = Instant::now();
    let mut last = start;
    let mut all_data = Vec::new();

    for i in 0..chunk_count {
        let data: Vec<u8> = vec![0; chunk_size];
        all_data.extend_from_slice(&data);

        let now = Instant::now();
        let chunk_time = now.duration_since(last);
        let total_time = now.duration_since(start);
        println!(
            "Chunk {} sent ({} MB): {:.2?} since last, total {:.2?}",
            i + 1,
            chunk_size / 1_000_000,
            chunk_time,
            total_time
        );
        last = now;
    }

    let duration = start.elapsed();
    println!("All chunks sent, total time: {:?}", duration);

    Ok(tauri::ipc::Response::new(all_data))
}


#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![send_chunks])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}