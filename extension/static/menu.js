// The browser supplies only the explicit selection, never the document.
const pending = new Map();
chrome.runtime.onInstalled.addListener(() => {
  chrome.contextMenus.create({
    id: "selection",
    contexts: ["selection"],
    title: chrome.i18n.getUILanguage().startsWith("it")
      ? "Apri selezione in ChatTransit"
      : "Open selection in ChatTransit",
  });
});
chrome.contextMenus.onClicked.addListener((info) => {
  if (info.menuItemId !== "selection" || !info.selectionText) return;
  const key = crypto.randomUUID();
  pending.set(key, info.selectionText);
  setTimeout(() => pending.delete(key), 30000);
  chrome.tabs.create({ url: chrome.runtime.getURL("index.html") + "#" + key });
});
chrome.runtime.onMessage.addListener((key, sender, send) => {
  if (
    sender.id !== chrome.runtime.id ||
    sender.url?.split("#")[0] !== chrome.runtime.getURL("index.html")
  )
    return;
  const text = pending.get(key);
  pending.delete(key);
  send(text ?? null);
});
