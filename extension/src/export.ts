import { zipSync, strToU8 } from "fflate";
import { type Native, type Chat, graph, path, native } from "./tree.ts";
export const formats = [
  "ChatTransit",
  "Open WebUI",
  "Markdown",
  "Markdown v1",
  "HTML",
  "JSONL",
  "TXT",
  "PDF",
  "JEX",
  "ZIP",
  "Raw",
] as const;
export type Format = (typeof formats)[number];
export const encode = (value: unknown) => JSON.stringify(value, null, 2);
const roleMarker =
  /^## (Prompt:|Response:|user|assistant|system|tool|developer)\r?$/m;
export function markdown(n: Native, structured: boolean, it: boolean) {
  const title = (n.title ?? "Conversation").replace(/[\r\n]/g, " ");
  const turns = n.messages.map((m) => {
    if (
      structured &&
      (roleMarker.test(m.content) ||
        !["user", "assistant", "developer", "tool", "system"].includes(m.role))
    )
      throw Error(
        it
          ? "Ruolo o marcatore ambiguo. Usa JSON."
          : "Ambiguous role or marker. Use JSON.",
      );
    return "## " + m.role + "\n" + m.content;
  });
  return (
    (structured ? "<!-- chattransit:v1 -->\n" : "") +
    "# " +
    title +
    "\n" +
    turns.join(structured ? "\n" : "\n\n")
  );
}

// Chat content stays inside an inert JSON block. No links or remote media are loaded.
export function html(n: Native, it: boolean) {
  const payload = JSON.stringify(n).replaceAll("<", "\\u003c");
  return `<!doctype html><html lang="${it ? "it" : "en"}"><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'">
<title>ChatTransit</title><style>body{font:17px/1.6 system-ui;margin:auto;max-width:760px;padding:5%;color:#142942;background:#f6f7fa}select,article{font:inherit;width:100%;padding:16px;box-sizing:border-box;border:1px solid #ccd7e0;border-radius:12px;background:white;margin:10px 0}article{white-space:pre-wrap;overflow-wrap:anywhere}b{display:block;color:#12695e}</style>
<header>ChatTransit</header><h1></h1><label>${it ? "Percorso" : "Path"} <select></select></label><main></main>
<script type="application/json" id="data">${payload}</script>
<script>
const data=JSON.parse(document.querySelector('#data').textContent),select=document.querySelector('select'),main=document.querySelector('main');
document.querySelector('h1').textContent=data.title||'Conversation';
const map=new Map(data.messages.map(m=>[m.id,m])),parents=new Set(data.messages.map(m=>m.parent));
for(const m of data.messages)if(!parents.has(m.id)||m.id===data.active)select.add(new Option(m.id+' · '+m.content.slice(0,90),m.id));
select.value=data.active;
select.onchange=()=>{const path=[];for(let m=map.get(select.value);m;m=map.get(m.parent))path.push(m);
main.replaceChildren();for(const m of path.reverse()){const a=document.createElement('article'),b=document.createElement('b');b.textContent=m.role;a.append(b,m.content);main.append(a)}};
select.onchange()</script></html>`;
}
export function archive(
  chats: Chat[],
  essential: boolean,
  it: boolean,
  separate: boolean,
) {
  const files: Record<string, Uint8Array> = {};
  let size = 0,
    filesCount = 0;
  function add(n: Native, key: string) {
    if (++filesCount > 5000)
      throw Error(
        it
          ? "Oltre 5000 chat. Riduci la selezione."
          : "More than 5000 chats. Reduce selection.",
      );
    const bytes = strToU8(encode(n));
    size += bytes.length;
    if (size > 64 * 1024 * 1024)
      throw Error(
        it
          ? "Archivio oltre 64 MiB. Riduci la selezione."
          : "Archive exceeds 64 MiB. Reduce selection.",
      );
    files[key + ".json"] = bytes;
  }
  for (const [i, c] of chats.entries()) {
    const g = graph(c);
    if (separate) {
      for (const [j, m] of g.leaves.entries())
        add(
          native(c, path(g, m.id), m.id, essential),
          "chat-" + (i + 1) + "/branch-" + (j + 1),
        );
    } else
      add(
        native(
          c,
          g.rows.map((r) => r.m),
          c.chat.history.currentId,
          essential,
        ),
        "chat-" + (i + 1),
      );
  }
  return zipSync(files, { level: 0 });
}
export function download(data: string | Uint8Array | File, name: string) {
  const blob =
    data instanceof File
      ? data
      : new Blob([typeof data === "string" ? data : new Uint8Array(data)], {
          type: "application/octet-stream",
        });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.download = name;
  a.href = url;
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 30000);
}
