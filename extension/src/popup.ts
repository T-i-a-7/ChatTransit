import "./style.css";
const it = navigator.language.startsWith("it");
document.documentElement.lang = it ? "it" : "en";
const el = document.querySelector("#app")!;
el.className = "popup";
el.innerHTML =
  '<strong>ChatTransit</strong><p></p><button class="primary"></button><small></small>';
el.querySelector("p")!.textContent = it
  ? "Seleziona del testo e usa il tasto destro per inviarlo a ChatTransit. Per tutti i rami apri un export locale."
  : "Right-click selected text to send it to ChatTransit. For all branches, open a local export.";
const button = el.querySelector("button")!;
button.textContent = it ? "Apri area di lavoro  ↗" : "Open workspace  ↗";
button.onclick = () =>
  chrome.tabs.create({ url: chrome.runtime.getURL("index.html") });
el.querySelector("small")!.textContent = it
  ? "Elaborazione locale · Nessuna cronologia"
  : "Local processing · No history access";
