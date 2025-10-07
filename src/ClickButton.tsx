import { invoke } from '@tauri-apps/api/core';

function ClickButton() {
  const handleClick = async () => {
    const startTime = performance.now();
    console.log('Starting send_chunks request...');

    try {
      const response = await invoke<Uint8Array>('send_chunks');

      const endTime = performance.now();
      const totalTime = endTime - startTime;

      // Calculate sum of all values
      let sum = 0;
      for (let i = 0; i < response.length; i++) {
        sum += response[i];
      }

      console.log(
        `Received all data: ${response.byteLength / 1024 / 1024} MB, ` +
        `total time: ${totalTime.toFixed(2)} ms`
      );
      console.log(`Transfer rate: ${(response.byteLength / 1024 / 1024 / (totalTime / 1000)).toFixed(2)} MB/s`);
      console.log(`Sum of all values: ${sum}`);
    } catch (error) {
      console.error('Error invoking send_chunks:', error);
    }
  };

  return <button onClick={handleClick}>Click Me</button>;
}

export default ClickButton;
