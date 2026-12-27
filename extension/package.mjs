import {
  readFileSync,
  readdirSync,
  writeFileSync,
  cpSync,
  rmSync,
} from "node:fs";
import { zipSync } from "fflate";
const version = JSON.parse(readFileSync("package.json")).version;
for (const browser of ["chromium", "firefox"]) {
  const dir = "dist/" + browser;
  const firefox = browser === "firefox";
  const manifest = {
    manifest_version: 3,
    name: "ChatTransit",
    version,
    description:
      "Review chat branches and export local conversations to Open WebUI, Markdown and offline HTML.",
    icons: { 128: "icon.png" },
    permissions: ["contextMenus"],
    action: { default_popup: "popup.html", default_title: "ChatTransit" },
    background: firefox
      ? { scripts: ["menu.js"] }
      : { service_worker: "menu.js" },
    ...(firefox
      ? {
          browser_specific_settings: {
            gecko: {
              id: "chattransit@t-i-a-7.github.io",
              strict_min_version: "140.0",
              data_collection_permissions: { required: ["none"] },
            },
          },
        }
      : {}),
    content_security_policy: {
      extension_pages:
        "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; object-src 'none'; base-uri 'none'; form-action 'none'; connect-src 'self'",
    },
  };
  rmSync(dir, { recursive: true, force: true });
  cpSync("dist/app", dir, { recursive: true });
  writeFileSync(dir + "/manifest.json", JSON.stringify(manifest, null, 2));
  const entries = {};
  function collect(path) {
    for (const file of readdirSync(dir + "/" + path, { withFileTypes: true })) {
      const key = path + file.name;
      if (file.isDirectory()) collect(key + "/");
      else entries[key] = new Uint8Array(readFileSync(dir + "/" + key));
    }
  }
  collect("");
  writeFileSync("dist/chattransit-" + browser + ".zip", zipSync(entries));
}
