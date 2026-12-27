import type { Native } from "./tree";
// Single-note JEX. A POSIX tar member contains the note body and its
// metadata, separated by a blank line. No resources are fetched.
export function jex(n: Native) {
  const id = crypto.randomUUID().replaceAll("-", "");
  const title = (n.title || "Conversation").replace(/[\r\n]/g, " ");
  const date = new Date().toISOString();
  const body = n.messages
    .map((m) => "## " + m.role + "\n\n" + m.content)
    .join("\n\n");
  const text = [
    title,
    body,
    [
      "id: " + id,
      "parent_id: ",
      "created_time: " + date,
      "updated_time: " + date,
      "user_created_time: " + date,
      "user_updated_time: " + date,
      "markup_language: 1",
      "type_: 1",
    ].join("\n"),
  ].join("\n\n");
  const encoder = new TextEncoder();
  const bytes = encoder.encode(text);
  const tar = new Uint8Array(512 * (3 + Math.ceil(bytes.length / 512)));
  const put = (offset: number, s: string) => tar.set(encoder.encode(s), offset);
  const octal = (num: number, width: number) =>
    num.toString(8).padStart(width, "0");
  put(0, id + ".md");
  put(100, "0000600\0" + "0000000\0" + "0000000\0");
  put(124, octal(bytes.length, 11));
  put(136, octal(Math.floor(Date.now() / 1000), 11));
  put(148, "        0");
  put(257, "ustar\0" + "00");
  put(
    148,
    octal(
      tar.subarray(0, 512).reduce((a, b) => a + b, 0),
      6,
    ) + "\0 ",
  );
  tar.set(bytes, 512);
  return tar;
}
