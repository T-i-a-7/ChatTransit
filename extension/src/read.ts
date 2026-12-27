import type { Report } from "./tree";
export function read(file: File, it: boolean): Promise<Report> {
  if (file.size > 128 * 1024 * 1024)
    throw Error(it ? "Limite di 128 MiB per file." : "128 MiB per file limit.");
  return new Promise((resolve, reject) => {
    const worker = new Worker(new URL("./engine.ts", import.meta.url), {
      type: "module",
    });
    const timeout = setTimeout(
      () =>
        fail(
          it ? "Tempo esaurito. Dividi il file." : "Timed out. Split the file.",
        ),
      60000,
    );
    function stop() {
      clearTimeout(timeout);
      worker.terminate();
    }
    function fail(message: string) {
      stop();
      reject(Error(message));
    }
    worker.onerror = () =>
      fail(
        it ? "Impossibile avviare il motore locale." : "Local engine failed.",
      );
    worker.onmessage = ({ data }) => {
      if (data.error) fail(data.error);
      else {
        stop();
        resolve(data.report);
      }
    };
    worker.postMessage({ file, it });
  });
}
