import { chromium } from "playwright";
import { resolve } from "node:path";
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
const dir = resolve("dist/chromium");
const context = await chromium.launchPersistentContext("", {
  channel: "chromium",
  headless: true,
  locale: "en-US",
  args: ["--disable-extensions-except=" + dir, "--load-extension=" + dir],
});
try {
  const worker =
    context.serviceWorkers()[0] ??
    (await context.waitForEvent("serviceworker", { timeout: 10000 }));
  const p = await context.newPage();
  p.setDefaultTimeout(5000);
  p.on("pageerror", console.error);
  p.on("console", (m) => {
    if (m.type() === "error") console.error(m.text());
  });
  const base =
    new URL(worker.url()).origin === "null"
      ? worker.url().split("/menu.js")[0]
      : new URL(worker.url()).origin;
  await p.goto(base + "/index.html");
  if (process.env.SCREENSHOTS)
    await p.screenshot({ path: "../.local/welcome.png" });
  await p.getByText("Explore an example", { exact: false }).click();
  await p.locator("article").first().waitFor();
  if (process.env.SCREENSHOTS)
    await p.screenshot({ path: "../.local/studio.png", fullPage: true });
  await p.getByLabel("Set active 3").click();
  await p.getByLabel("Compare 2").click();
  await p.getByLabel("Compare 3").click();
  await p.getByText("Compare (2)").click();
  assert.equal(await p.locator(".compare article").count(), 2);
  const select = p.locator("aside select");
  await select.first().selectOption({ label: "Open WebUI" });
  async function save() {
    const [dl] = await Promise.all([
      p.waitForEvent("download"),
      p.locator("aside .primary").click(),
    ]);
    return readFileSync(await dl.path());
  }
  const json = JSON.parse(await save())[0];
  assert.equal(json.chat.messages.at(-1).content, "BRANCH_BLUE");
  assert.equal(Object.keys(json.chat.history.messages).length, 3);
  await select.nth(1).selectOption("active");
  assert.equal(
    Object.keys(JSON.parse(await save())[0].chat.history.messages).length,
    2,
  );
  await select.nth(1).selectOption("all");
  for (const label of [
    "Raw",
    "HTML",
    "ZIP",
    "Markdown",
    "Markdown v1",
    "JEX",
    "JSONL",
    "TXT",
    "ChatTransit",
  ]) {
    await select.first().selectOption({ label });
    console.log(label);
    await p.waitForTimeout(300);
    const data = await save().catch(async (e) => {
      console.log(await p.locator("body").innerText());
      throw e;
    });
    assert.ok(data.length);
    if (label === "HTML") {
      const html = await context.newPage();
      await html.setContent(data.toString());
      assert.match(await html.locator("main").innerText(), /BRANCH_BLUE/);
      await html.locator("select").selectOption({ index: 0 });
      assert.match(await html.locator("main").innerText(), /BRANCH_RED/);
      await html.close();
    }
  }
  await p.getByText("Clear & close").click();
  await p.locator("input[type=file]").setInputFiles("../fixtures/demo.zip");
  await p.locator("article").first().waitFor();
  await p.getByText("Clear & close").click();
  await p.locator("textarea").fill("hello <b>literal</b>");
  await p.getByText("Review text").click();
  await p.locator("article").first().waitFor();
  assert.equal(
    JSON.parse(await save()).messages[0].content,
    "hello <b>literal</b>",
  );
  await select.first().selectOption({ label: "PDF" });
  await p.getByText("Check & preview").click();
  await p.locator(".preview").waitFor();
  assert.ok((await p.pdf()).length > 1000);
  assert.deepEqual(
    await worker.evaluate(() => chrome.runtime.getManifest().permissions),
    ["contextMenus"],
  );
  await worker.evaluate(() => pending.set("demo-key", "Synthetic selection"));
  await p.goto(base + "/popup.html");
  await p.goto(base + "/index.html#demo-key");
  await p.locator("article").first().waitFor();
  assert.match(
    await p.locator("article").first().innerText(),
    /Synthetic selection/,
  );
  assert.equal(await worker.evaluate(() => pending.has("demo-key")), false);
  console.log("Chromium OK");
} finally {
  await context.close();
}
