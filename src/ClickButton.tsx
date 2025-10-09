import { useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';

function ClickButton() {
  const [isPlaying, setIsPlaying] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [stats, setStats] = useState({ totalChunks: 0, totalBytes: 0, pullCount: 0 });
  const pullLoopRef = useRef(false);

  const startPullLoop = async () => {
    const maxItemsPerPull = 60;
    let pullIteration = 0;
    let totalChunks = 0;
    let totalBytes = 0;
    const loopStartTime = performance.now();

    console.log('[FRONTEND PULL LOOP] Starting pull loop');

    while (pullLoopRef.current) {
      pullIteration++;
      const pullStart = performance.now();

      try {
        // Call pull command
        const response = await invoke<ArrayBuffer>('pull', {
          maxItems: maxItemsPerPull,
        });
        let uint8view = new Uint8Array(response);
        console.log(uint8view);
        const pullEnd = performance.now();
        const pullTime = pullEnd - pullStart;
        const totalElapsed = pullEnd - loopStartTime;

        const bytesReceived = response.byteLength;
        totalBytes += bytesReceived;
        const chunksReceived = bytesReceived > 0 ? Math.floor(bytesReceived / 150000) : 0;
        totalChunks += chunksReceived;

        console.log(`[FRONTEND PULL] Iteration number : ${pullIteration} | Pull time: ${pullTime.toFixed(2)}ms | Total elapsed: ${totalElapsed.toFixed(2)}ms`);

        setStats({ totalChunks, totalBytes, pullCount: pullIteration });

      } catch (err) {
        console.error(`[FRONTEND PULL LOOP] Error:`, err);
        setError(String(err));
        break;
      }
    }

    const finalElapsed = performance.now() - loopStartTime;
    console.log(`[FRONTEND PULL LOOP] Stopped. Total time: ${finalElapsed.toFixed(2)}ms`);
  };

  // Handle play/pause toggle with stream start and pull loop
  const togglePlayPause = async () => {
    const newPlayingState = !isPlaying;
    setIsPlaying(newPlayingState);

    if (newPlayingState) {
      try {
        console.log('[FRONTEND] ========== STARTING STREAM ==========');
        const invokeStart = performance.now();

        // Call the start_stream command - returns acknowledgment immediately
        const response = await invoke<{ success: boolean; message: string }>('start_stream', {
          timestamp: 0.0,
        });

        const invokeEnd = performance.now();
        const totalInvokeTime = invokeEnd - invokeStart;

        console.log(`[FRONTEND] start_stream completed in ${totalInvokeTime.toFixed(2)}ms`);
        console.log(`[FRONTEND] Response:`, response);

        // Validate response
        if (response.success) {
          console.log('[FRONTEND] ✓ Stream started successfully');

          // Reset stats
          setStats({ totalChunks: 0, totalBytes: 0, pullCount: 0 });

          // Start pull loop
          pullLoopRef.current = true;
          startPullLoop();
        } else {
          console.error('[FRONTEND] ✗ Stream start failed:', response.message);
          setError(response.message);
          setIsPlaying(false);
        }

      } catch (err) {
        console.error('[FRONTEND] ✗ Stream start error:', err);
        setError(String(err));
        setIsPlaying(false);
      }
    } else {
      // Stop pull loop
      console.log('[FRONTEND] Stopping pull loop...');
      pullLoopRef.current = false;
    }
  };

  const handleStop = async () => {
    console.log('[FRONTEND] ========== STOPPING STREAM ==========');

    // Stop pull loop
    pullLoopRef.current = false;
    setIsPlaying(false);

    try {
      const response = await invoke<string>('stop_stream');
      console.log('[FRONTEND] stop_stream response:', response);
    } catch (err) {
      console.error('[FRONTEND] Error stopping stream:', err);
    }
  };

  return (
    <div>
      <button onClick={togglePlayPause}>
        {isPlaying ? 'Pause Stream' : 'Play Stream'}
      </button>
      <button onClick={handleStop} disabled={!isPlaying}>
        Stop Stream
      </button>
      <div>
        <p>Total Chunks: {stats.totalChunks}</p>
        <p>Total Bytes: {stats.totalBytes}</p>
        <p>Pull Count: {stats.pullCount}</p>
        {error && <p style={{ color: 'red' }}>Error: {error}</p>}
      </div>
    </div>
  );
}

export default ClickButton;
