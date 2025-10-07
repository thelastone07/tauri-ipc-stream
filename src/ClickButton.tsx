import { useRef } from 'react';
import { invoke } from '@tauri-apps/api/core';

function ClickButton() {
  const workerRef = useRef<Worker | null>(null);

  const handleClick = async () => {
    const startTime = performance.now();
    console.log('[Main] Starting send_chunks request...');

    // Create worker if not exists
    if (!workerRef.current) {
      workerRef.current = new Worker(
        new URL('./dataWorker.ts', import.meta.url),
        { type: 'module' }
      );

      workerRef.current.onmessage = (e: MessageEvent) => {
        if (e.data.type === 'SUM_COMPLETE') {
          console.log(
            `[Main] Worker result: sum = ${e.data.sum}, ` +
            `processing time: ${e.data.processingTime.toFixed(2)} ms`
          );
        }
      };

      workerRef.current.onerror = (error) => {
        console.error('[Main] Worker error:', error);
      };
    }

    try {
      const response = await invoke<Uint8Array>('send_chunks');

      const endTime = performance.now();
      const totalTime = endTime - startTime;

      console.log(
        `[Main] Received all data: ${response.byteLength / 1024 / 1024} MB, ` +
        `transfer time: ${totalTime.toFixed(2)} ms`
      );
      console.log(`[Main] Transfer rate: ${(response.byteLength / 1024 / 1024 / (totalTime / 1000)).toFixed(2)} MB/s`);

      // Offload sum calculation to worker
      console.log('[Main] Sending data to worker for sum calculation...');
      workerRef.current.postMessage({
        type: 'CALCULATE_SUM',
        data: response
      });

    } catch (error) {
      console.error('[Main] Error invoking send_chunks:', error);
    }
  };

  return <button onClick={handleClick}>Click Me</button>;
}

export default ClickButton;
