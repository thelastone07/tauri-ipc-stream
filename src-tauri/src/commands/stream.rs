use std::{
    sync::{Arc, Mutex, atomic::{AtomicBool, AtomicU64, Ordering}},
    collections::VecDeque,
    time::Instant,
};
use once_cell::sync::Lazy;
use tokio::task::JoinHandle;
use serde::Serialize;

pub type Result<T> = std::result::Result<T, String>;

type DataChunk = Vec<u8>;

const MAX_QUEUE_SIZE: usize = 90;

struct StreamState {
    running: Arc<AtomicBool>,
    queue: Arc<Mutex<VecDeque<DataChunk>>>,
    task_handle: Mutex<Option<JoinHandle<()>>>,
    timestamp: Arc<AtomicU64>, // Store timestamp as f64 bits
}

impl StreamState {
    fn new() -> Self {
        Self {
            running: Arc::new(AtomicBool::new(false)),
            queue: Arc::new(Mutex::new(VecDeque::new())),
            task_handle: Mutex::new(None),
            timestamp: Arc::new(AtomicU64::new(0)),
        }
    }
}

static STREAM_STATE: Lazy<StreamState> = Lazy::new(StreamState::new);

#[derive(Serialize)]
pub struct StartStreamResponse {
    success: bool,
    message: String,
}

async fn producer(
    running: Arc<AtomicBool>,
    queue: Arc<Mutex<VecDeque<DataChunk>>>,
    timestamp_atomic: Arc<AtomicU64>,
) {
    let initial_timestamp = f64::from_bits(timestamp_atomic.load(Ordering::Relaxed));
    println!("[BACKEND TASK] Starting streaming task at timestamp: {}", initial_timestamp);

    let target_chunk_size = 150_000; 
    let mut total_chunks_generated = 0;
    let mut total_push_time = std::time::Duration::ZERO;
    let mut push_count = 0;

    while running.load(Ordering::Relaxed) {
        let current_queue_size = {
            let q = queue.lock().unwrap();
            q.len()
        };

        if current_queue_size >= MAX_QUEUE_SIZE {
            println!("[BACKEND TASK] Queue full ({}/{}), sleeping 1 sec", current_queue_size, MAX_QUEUE_SIZE);
            tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
            continue;
        }

        let chunks_to_generate = MAX_QUEUE_SIZE - current_queue_size;

        for i in 0..chunks_to_generate {
            if !running.load(Ordering::Relaxed) {
                break;
            }

            // Generate fake JPEG-like binary data
            let mut jpeg_data: Vec<u8> = Vec::with_capacity(target_chunk_size);
            jpeg_data.push(0xFF);
            jpeg_data.push(0xD8); //start bytes

            // Fill with deterministic bytes based on chunk index
            let filler_byte = 255 as u8;
            for _ in 0..(target_chunk_size - 4) {
                jpeg_data.push(filler_byte);
            }

            jpeg_data.push(0xFF);
            jpeg_data.push(0xD9); // EOI marker

            println!(
                "[BACKEND TASK] Generated fake JPEG chunk {}: actual size = {} bytes",
                total_chunks_generated + 1,
                jpeg_data.len()
            );

            // Measure push time
            let push_start = Instant::now();
            {
                let mut q = queue.lock().unwrap();
                q.push_back(jpeg_data);
                let queue_size = q.len();

                let push_duration = push_start.elapsed();
                total_push_time += push_duration;
                push_count += 1;
                let avg_push_time = total_push_time / push_count;

                println!(
                    "[BACKEND TASK] Pushed chunk {} to queue (queue size: {}) - Push time: {:.2?}, Avg push time: {:.2?}",
                    total_chunks_generated + 1,
                    queue_size,
                    push_duration,
                    avg_push_time
                );
            }

            total_chunks_generated += 1;

        }
    }

    running.store(false, Ordering::Relaxed);
    println!(
        "[BACKEND TASK] Streaming task completed. Total chunks generated: {}, Average push time: {:.2?}",
        total_chunks_generated,
        if push_count > 0 { total_push_time / push_count } else { std::time::Duration::ZERO }
    );
}

#[tauri::command]
pub async fn start_stream(timestamp: f64) -> Result<StartStreamResponse> {
    println!("[BACKEND] start_stream called with timestamp: {}", timestamp);

    // Check if already running
    if STREAM_STATE.running.load(Ordering::Relaxed) {
        println!("[BACKEND] Stream already running, returning error");
        return Err("Stream is already running".to_string());
    }

    // Clear queue
    {
        let mut queue = STREAM_STATE.queue.lock().unwrap();
        queue.clear();
        println!("[BACKEND] Queue cleared");
    }

    // Abort existing task if any
    {
        let mut task_handle = STREAM_STATE.task_handle.lock().unwrap();
        if let Some(handle) = task_handle.take() {
            handle.abort();
            println!("[BACKEND] Aborted existing task");
        }
    }

    // Set initial timestamp
    STREAM_STATE.timestamp.store(timestamp.to_bits(), Ordering::Relaxed);

    // Set running flag
    STREAM_STATE.running.store(true, Ordering::Relaxed);
    println!("[BACKEND] Running flag set to true");

    // Spawn streaming task as separate background task
    let running = Arc::clone(&STREAM_STATE.running);
    let queue = Arc::clone(&STREAM_STATE.queue);
    let timestamp_atomic = Arc::clone(&STREAM_STATE.timestamp);

    let handle = tokio::spawn(async move {
        producer(running, queue, timestamp_atomic).await;
    });

    {
        let mut task_handle = STREAM_STATE.task_handle.lock().unwrap();
        *task_handle = Some(handle);
    }

    println!("[BACKEND] Streaming task spawned as background task, returning acknowledgment");

    // Return immediately
    Ok(StartStreamResponse {
        success: true,
        message: format!("Stream started at timestamp {}", timestamp),
    })
}

#[tauri::command]
pub fn stop_stream() -> Result<String> {
    println!("[BACKEND] stop_stream called");

    // Set running flag to false
    STREAM_STATE.running.store(false, Ordering::Relaxed);

    // Abort task
    {
        let mut task_handle = STREAM_STATE.task_handle.lock().unwrap();
        if let Some(handle) = task_handle.take() {
            handle.abort();
            println!("[BACKEND] Task aborted");
        }
    }

    // Clear queue
    {
        let mut queue = STREAM_STATE.queue.lock().unwrap();
        queue.clear();
        println!("[BACKEND] Queue cleared");
    }

    println!("[BACKEND] Stream stopped");
    Ok("Stream stopped".to_string())
}

#[tauri::command]
pub fn seek_stream(timestamp: f64) -> Result<String> {
    println!("[BACKEND] seek_stream called with timestamp: {}", timestamp);

    // Acquire lock and clear/drain the queue
    {
        let mut queue = STREAM_STATE.queue.lock().unwrap();
        queue.clear();
        println!("[BACKEND] Queue cleared for seek operation");
    }

    // Update the producer's read position via atomic timestamp
    STREAM_STATE.timestamp.store(timestamp.to_bits(), Ordering::Relaxed);
    println!("[BACKEND] Timestamp updated to: {}", timestamp);

    // Return acknowledgment
    Ok(format!("Seeked to timestamp {}", timestamp))
}

#[tauri::command]
pub fn pull(max_items: usize) -> Result<tauri::ipc::Response> {
    let call_start = Instant::now();
    println!("[BACKEND PULL] ========== PULL REQUEST START ==========");
    println!("[BACKEND PULL] Requested max_items: {}", max_items);

    // Check queue size before locking
    let queue_size_before = {
        let q = STREAM_STATE.queue.lock().unwrap();
        q.len()
    };
    println!("[BACKEND PULL] Queue size before pull: {}", queue_size_before);

    let lock_start = Instant::now();

    // Lock the queue and drain up to max_items chunks
    let mut all_data = Vec::new();
    let mut chunks_pulled = 0;
    let queue_size_after;
    {
        let mut queue = STREAM_STATE.queue.lock().unwrap();
        let lock_time = lock_start.elapsed();
        println!("[BACKEND PULL] Queue lock acquired in {:.2?}", lock_time);

        let items_to_pull = max_items.min(queue.len());
        println!("[BACKEND PULL] Will pull {} chunks", items_to_pull);

        let drain_start = Instant::now();
        for i in 0..items_to_pull {
            if let Some(chunk) = queue.pop_front() {
                let chunk_size = chunk.len();
                all_data.extend_from_slice(&chunk);
                chunks_pulled += 1;

                if i < 3 || i >= items_to_pull - 1 {
                    println!("[BACKEND PULL] Chunk {}: {} bytes (total so far: {} bytes)",
                        i + 1, chunk_size, all_data.len());
                }
            }
        }
        let drain_time = drain_start.elapsed();
        println!("[BACKEND PULL] Drained {} chunks in {:.2?}", chunks_pulled, drain_time);

        queue_size_after = queue.len();
    }

    let total_time = call_start.elapsed();
    let data_size_kb = all_data.len() as f64 / 1_000.0;
    let throughput_mbps = (all_data.len() as f64 * 8.0) / (total_time.as_secs_f64() * 1_000_000.0);

    println!("[BACKEND PULL] Queue size after pull: {}", queue_size_after);
    println!("[BACKEND PULL] Total data size: {:.2} KB ({} bytes)", data_size_kb, all_data.len());
    println!("[BACKEND PULL] Total time: {:.2?}", total_time);
    println!("[BACKEND PULL] Throughput: {:.2} Mbps", throughput_mbps);
    println!("[BACKEND PULL] ========== PULL REQUEST END ==========\n");

    // Return the chunks to the frontend as binary data in Response
    Ok(tauri::ipc::Response::new(all_data))
}

