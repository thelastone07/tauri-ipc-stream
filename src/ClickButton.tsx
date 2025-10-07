import { invoke } from '@tauri-apps/api/core';

function ClickButton() {
  const handleClick = async () => {
    // alert('Button clicked!');
    const startTime = performance.now();
    console.log('Starting send_chunks request...');

    try {
      // Invoke with custom headers
      console.log('Invoking with headers: chunk_count=5, chunk_size=1000000');

      const response = await invoke<Uint8Array>('send_chunks', new Uint8Array([]), {
        headers: {
          chunk_count: "100",
          chunk_size: "1000000",
        },
      });

      const endTime = performance.now();
      const totalTime = endTime - startTime;

      console.log(
        `Received all data: ${response.byteLength / 1024 / 1024} MB, ` +
        `total time: ${totalTime.toFixed(2)} ms`
      );
      console.log(`Transfer rate: ${(response.byteLength / 1024 / 1024 / (totalTime / 1000)).toFixed(2)} MB/s`);
      // alert('Success! Check console for logs');
    } catch (error) {
      console.error('Error invoking send_chunks:', error);
      // alert('Error: ' + error);
    }
  };

  return <button onClick={handleClick}>Click Me - Updated!</button>;
}

export default ClickButton;
