import init, { import_file } from "../generated/core.js";
import type { Report } from "./tree";
const ready = init();
self.onmessage = async ({ data }: { data: { file: File; it: boolean } }) => {
  try {
    await ready;
    const report: Report = JSON.parse(
      import_file(
        data.file.name,
        new Uint8Array(await data.file.arrayBuffer()),
        data.it,
      ),
    );
    self.postMessage({ report });
  } catch (error) {
    self.postMessage({ error: String(error) });
  }
};
