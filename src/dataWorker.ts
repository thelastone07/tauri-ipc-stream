self.onmessage = (e: MessageEvent) => {
  if (e.data.type === 'CALCULATE_SUM') {
    const startTime = performance.now();
    const data = e.data.data as Uint8Array;

    console.log(`[Worker] Processing ${data.byteLength / 1024 / 1024} MB of data...`);

    // Calculate sum of all values
    let sum = 0;
    for (let i = 0; i < data.length; i++) {
      sum += data[i];
    }

    const endTime = performance.now();
    const processingTime = endTime - startTime;

    console.log(`[Worker] Sum calculation complete: ${sum}`);
    console.log(`[Worker] Processing time: ${processingTime.toFixed(2)} ms`);

    // Send result back to main thread
    self.postMessage({
      type: 'SUM_COMPLETE',
      sum: sum,
      processingTime: processingTime,
      byteLength: data.byteLength
    });
  }
};
