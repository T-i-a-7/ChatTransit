import assert from "node:assert/strict";
import test from "node:test";
import { readFileSync } from "node:fs";
import { unzipSync } from "fflate";
import { graph, path, native, select } from "../src/tree.ts";
import { html, archive, markdown } from "../src/export.ts";
import { jex } from "../src/jex.ts";
import init, { import_file } from "../generated/core.js";
await init({ module_or_path: readFileSync("generated/core_bg.wasm") });
const parse = (name, data) => JSON.parse(import_file(name, data, false)).chats;
const files = (name) => parse(name, readFileSync("../fixtures/" + name));
const [c] = files("branches.json");
const g = graph(c);
const n = native(c, select(g, "all", "b", []), "b", false);
test("wasm reads ZIP, JSON Lines, Markdown and branches", () => {
  assert.equal(files("demo.zip").length, 2);
  assert.equal(files("sample.jsonl").length, 2);
  assert.equal(files("roles.md")[0].chat.messages.length, 2);
  assert.equal(g.leaves.length, 2);
  assert.deepEqual(
    path(g, "b").map((m) => m.id),
    ["u", "b"],
  );
  assert.throws(() =>
    parse("bad.json", Buffer.from('{"messages":[],"messages":[]}')),
  );
});
test("selected paths share ancestors and retain answer order and endpoint", () => {
  assert.deepEqual(
    select(g, "branches", "b", ["b", "a"]).map((m) => m.id),
    ["u", "a", "b"],
  );
  const [copy] = parse("n.json", Buffer.from(JSON.stringify(n)));
  assert.equal(copy.chat.messages.at(-1).content, "BRANCH_BLUE");
  assert.equal(graph(copy).leaves.length, 2);
});
test("essential omits metadata, excludes unchecked text and drops dangling links", () => {
  const partial = native(c, select(g, "messages", "a", ["b"]), "a", true);
  const encoded = JSON.stringify(partial);
  assert.doesNotMatch(encoded, /RED|title|model|timestamp|created_at/);
  assert.equal(partial.messages[0].parent, null);
  assert.equal(partial.active, "m1");
  assert.equal(parse("n.json", Buffer.from(encoded)).length, 1);
});
test("standalone HTML encodes hostile chat text as data", () => {
  const hostile = { ...n, title: "</script><img src=x>" };
  assert.ok(!html(hostile, false).includes("<img"));
});
test("split archive and structured transcript reimport", () => {
  const z = archive([c], false, false, true);
  assert.equal(Object.keys(unzipSync(z)).length, 2);
  assert.equal(parse("export.zip", z).length, 2);
  const md = markdown(native(c, path(g, "a"), "a", false), true, false);
  assert.equal(parse("test.md", Buffer.from(md))[0].chat.messages.length, 2);
});
test("JEX contains a single note with a valid tar checksum", () => {
  const bytes = jex(n);
  const header = Buffer.from(bytes.slice(0, 512));
  const sum = parseInt(header.toString("ascii", 148, 154), 8);
  header.fill(32, 148, 156);
  assert.equal(
    header.reduce((a, b) => a + b, 0),
    sum,
  );
  assert.match(Buffer.from(bytes.slice(512)).toString(), /type_: 1/);
});
