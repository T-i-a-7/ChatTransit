<script lang="ts">
  import { jex } from "./jex";
  import { onMount, tick } from "svelte";
  import {
    graph,
    path,
    select,
    native,
    body,
    type Report,
    type Scope,
    type Message,
  } from "./tree";
  import {
    formats,
    archive,
    html,
    markdown,
    download,
    encode,
    type Format,
  } from "./export";
  import { read } from "./read";
  import demo from "../../fixtures/branches.json?raw";

  let it = $state(navigator.language.startsWith("it"));
  const t = (en: string, italian: string) => (it ? italian : en);
  $effect(() => {
    document.documentElement.lang = it ? "it" : "en";
  });
  let input: HTMLInputElement;
  let pasted = $state("");
  let search = $state("");
  let file = $state<File>();
  let report = $state.raw<Report>({ chats: [], warnings: [] });
  let index = $state(0),
    active = $state(""),
    checked = $state<string[]>([]),
    offset = $state(0);
  let format = $state<Format>("ChatTransit");
  let scope = $state<Scope>("all");
  let essential = $state(false),
    busy = $state(false),
    partial = $state(false),
    separate = $state(false),
    bulk = $state(false);
  let view = $state("tree"),
    problem = $state(""),
    status = $state("");
  let comparison = $state<string[]>([]);
  let preview = $state("");
  const pageSize = 80;
  const choices = $derived(
    report.chats
      .map((c, i) => ({ title: c.title, i }))
      .filter(
        (c) =>
          c.i === index ||
          c.title.toLowerCase().includes(search.trim().toLowerCase()),
      ),
  );
  const current = $derived(report.chats[index]);
  const tree = $derived(current ? graph(current) : null);
  const linear = $derived(
    ["Markdown", "Markdown v1", "TXT", "PDF", "JEX"].includes(format),
  );
  const raw = $derived(format === "Raw");
  const allChats = $derived(format === "ZIP" && bulk);
  const mode: Scope = $derived(
    raw || allChats ? "all" : linear ? "active" : scope,
  );
  const messages = $derived(tree ? select(tree, mode, active, checked) : []);
  const included = $derived(new Set(messages.map((m) => m.id)));
  const output = $derived(
    current ? native(current, messages, active, essential) : null,
  );
  const route = $derived(tree ? path(tree, active) : []);
  const rowList = $derived(
    tree
      ? view === "tree"
        ? tree.rows
        : route.map((m) => ({ m, depth: 0 }))
      : [],
  );
  $effect(() => {
    void [format, scope, active, checked, essential, bulk, separate, index];
    preview = "";
    status = "";
    problem = "";
  });
  function changeChat(i: number) {
    index = i;
    active = report.chats[i].chat.history.currentId;
    checked = [];
    comparison = [];
    offset = 0;
    scope = "all";
    view = "tree";
    preview = "";
    status = "";
    problem = "";
  }
  function reset() {
    file = undefined;
    report = { chats: [], warnings: [] };
    index = 0;
    active = "";
    comparison = [];
    checked = [];
    preview = "";
    search = "";
    pasted = "";
    problem = "";
    status = "";
    partial = false;
    bulk = false;
    separate = false;
    format = "ChatTransit";
  }
  async function load(f?: File, selection = false) {
    if (!f || busy) return;
    busy = true;
    problem = "";
    try {
      const source = selection
        ? new File(
            [
              JSON.stringify({
                title: it ? "Estratto" : "Excerpt",
                messages: [{ role: "user", content: await f.text() }],
              }),
            ],
            "selection.json",
          )
        : f;
      const next = await read(source, it);
      reset();
      file = f;
      report = next;
      partial = selection;
      changeChat(0);
    } catch (e) {
      problem = String(e);
    } finally {
      busy = false;
      input.value = "";
    }
  }
  function sendText(text: string) {
    if (text.trim()) load(new File([text], "selection.txt"), true);
  }
  onMount(() => {
    const key = location.hash.slice(1);
    if (key && globalThis.chrome?.runtime?.id) {
      chrome.runtime.sendMessage(key, (text: string) => {
        history.replaceState(null, "", location.pathname);
        if (text) sendText(text);
        else
          problem = t(
            "Selection expired. Paste the text instead.",
            "Selezione scaduta. Incolla il testo.",
          );
      });
    }
  });
  function toggle(id: string) {
    checked = checked.includes(id)
      ? checked.filter((k) => k !== id)
      : [...checked, id];
  }
  function compare(id: string) {
    comparison = comparison.includes(id)
      ? comparison.filter((k) => k !== id)
      : [...comparison.slice(-1), id];
  }
  function setView(v: string) {
    view = v;
    offset = 0;
  }
  function setActive(m: Message) {
    if (view === "path") offset = 0;
    active = m.id;
    if (mode === "branches" && !m.childrenIds.length && !checked.includes(m.id))
      toggle(m.id);
  }
  async function generate(save: boolean) {
    if (!output || !file || busy) return;
    busy = true;
    problem = "";
    status = "";
    preview = "";
    try {
      if (raw) {
        if (save) download(file, file.name);
        return;
      }
      const name = "chattransit-" + (index + 1);
      const encoded = encode(output);
      const canonical = allChats
        ? report
        : await read(new File([encoded], "review.json"), it);
      const chats = allChats
        ? canonical.chats.map((c, i) =>
            i === index
              ? {
                  ...c,
                  chat: { history: { ...c.chat.history, currentId: active } },
                }
              : c,
          )
        : canonical.chats;
      let result: string | Uint8Array = encoded;
      let suffix = "json";
      if (format === "Open WebUI") result = encode(chats);
      if (format === "JSONL") {
        result = JSON.stringify(output) + "\n";
        suffix = "jsonl";
      }
      if (format === "JEX") {
        result = jex(output);
        suffix = "jex";
      }
      if (format === "PDF") {
        preview = output.messages
          .map((m) => m.role + "\n" + m.content)
          .join("\n\n");
        await tick();
        if (save) window.print();
        else document.querySelector(".preview")?.scrollIntoView();
        return;
      }
      if (format === "TXT") {
        result = output.messages
          .map((m) => m.role + "\n" + m.content)
          .join("\n\n");
        suffix = "txt";
      }
      if (format === "HTML") {
        result = html(output, it);
        suffix = "html";
      }
      if (format === "Markdown" || format === "Markdown v1") {
        result = markdown(output, format === "Markdown v1", it);
        suffix = "md";
        if (format === "Markdown v1") {
          const parsed = await read(new File([result], "check.md"), it);
          const turns = parsed.chats[0].chat.history.messages;
          if (Object.keys(turns).length !== output.messages.length)
            throw Error(
              t(
                "Ambiguous transcript. Use JSON.",
                "Trascrizione ambigua. Usa JSON.",
              ),
            );
        }
      }
      if (format === "ZIP") {
        result = archive(chats, essential, it, separate);
        await read(new File([new Uint8Array(result)], "check.zip"), it);
        suffix = "zip";
      }
      if (save) download(result, name + "." + suffix);
      else {
        const text =
          typeof result === "string"
            ? result
            : format === "JEX"
              ? markdown(output, false, it)
              : chats
                  .map((c) => (essential ? "Conversation" : c.title))
                  .join("\n");
        preview = text.slice(0, 32000) + (text.length > 32000 ? "\n…" : "");
        await tick();
        document.querySelector(".preview")?.scrollIntoView();
      }
      status =
        t("Validated", "Verificato") +
        " · " +
        Math.ceil(
          (typeof result === "string"
            ? new Blob([result]).size
            : result.length) / 1024,
        ) +
        " KiB";
    } catch (e) {
      problem = String(e);
      await tick();
      document.querySelector("[role=alert]")?.scrollIntoView();
    } finally {
      busy = false;
    }
  }
</script>

<header>
  <div class="brand">
    <svg width="37" height="37" viewBox="0 0 40 40" aria-hidden="true">
      <rect width="40" height="40" rx="12" fill="#152e43" /><path
        d="M7 20H15Q21 20 21 14T27 8H32M15 20Q21 20 21 26T27 32H32"
        stroke="#61ddbe"
        stroke-width="3"
        fill="none"
      /><circle cx="8" cy="20" r="3" fill="white" /><circle
        cx="31"
        cy="8"
        r="3"
        fill="#a3d8ff"
      /><circle cx="31" cy="32" r="3" fill="#61ddbe" />
    </svg>ChatTransit
  </div>
  <div class="actions">
    <small class="local">
      ● {t("On this device", "Su questo dispositivo")}
    </small>
    <button class="sub" disabled={busy} onclick={() => (it = !it)}>
      {it ? "EN" : "IT"}
    </button>
    {#if current}<button disabled={busy} onclick={reset}>
        {t("Clear & close", "Svuota e chiudi")}
      </button>{/if}
  </div>
</header>
<input
  hidden
  bind:this={input}
  type="file"
  accept=".zip,.json,.jsonl,.ndjson,.txt,.md"
  onchange={() => load(input.files?.[0])}
/>
<main>
  {#if busy}<div class="notice" role="status">
      {t("Processing locally…", "Elaborazione locale…")}
    </div>{/if}
  {#if problem}<div class="notice error" role="alert">{problem}</div>{/if}
  {#if !current}
    <section class="welcome">
      <div class="kicker">
        CHATTRANSIT / {t("LOCAL WORKSPACE", "AREA LOCALE")}
      </div>
      <h1>
        {t("Your chats,", "Le tue chat,")}<br /><em>
          {t("branches included.", "rami inclusi.")}
        </em>
      </h1>
      <p>
        {t(
          "Compare replies, choose the paths to keep and take your conversations to Open WebUI or an offline archive.",
          "Confronta le risposte, scegli i percorsi da conservare e porta le conversazioni su Open WebUI o in un archivio offline.",
        )}
      </p>
      <div class="cards">
        <section class="panel open">
          <div class="kicker">01 / {t("ARCHIVE", "ARCHIVIO")}</div>
          <h2>{t("Open an export", "Apri un export")}</h2>
          <p>
            {t(
              "For all available branches, choose a ChatGPT ZIP, conversations.json or raw JSON.",
              "Per tutti i rami disponibili scegli uno ZIP di ChatGPT, conversations.json o un JSON raw.",
            )}
          </p>
          <button class="primary" disabled={busy} onclick={() => input.click()}>
            {t("Choose file", "Scegli file")} <span>↗</span>
          </button>
          <small>ZIP · JSON · JSONL · MD · TXT / 128 MiB</small>
        </section>
        <section class="panel">
          <div class="kicker">02 / {t("EXCERPT", "ESTRATTO")}</div>
          <h2>{t("Paste text", "Incolla testo")}</h2>
          <textarea
            bind:value={pasted}
            aria-label={t("Text", "Testo")}
            placeholder={t(
              "One verbatim message. No inferred roles or branches.",
              "Un messaggio letterale. Nessuna deduzione di ruoli o rami.",
            )}></textarea>
          <button
            disabled={busy || !pasted.trim()}
            onclick={() => sendText(pasted)}
          >
            {t("Review text", "Verifica testo")} →
          </button>
        </section>
      </div>
      <button
        class="link"
        disabled={busy}
        onclick={() => load(new File([demo], "demo.json"))}
      >
        {t(
          "Explore an example with two replies",
          "Esplora un esempio con due risposte",
        )} →
      </button>
      <p class="fine">
        {t(
          "No uploads. No account. Files stay in this tab until cleared or closed.",
          "Nessun invio o account. I dati restano nella scheda finché la svuoti o la chiudi.",
        )}
      </p>
    </section>
  {:else if tree}
    <div class="heading">
      <div>
        <div class="kicker">
          {index + 1} / {report.chats.length} · {tree.rows.length}
          {t("MESSAGES", "MESSAGGI")} · {tree.leaves.length}
          {t("PATHS", "PERCORSI")}
        </div>
        <h2>{current.title}</h2>
      </div>
      {#if report.chats.length > 1}<div class="picker">
          {#if report.chats.length > 8}<input
              type="search"
              placeholder={t("Find a chat…", "Cerca chat…")}
              bind:value={search}
            />{/if}<select
            aria-label="Chat"
            value={index}
            disabled={busy}
            onchange={(e) => changeChat(Number(e.currentTarget.value))}
          >
            {#each choices as c}<option value={c.i}>
                {c.i + 1} · {c.title}
              </option>{/each}
          </select>
        </div>{/if}
    </div>
    {#if partial}<div class="notice">
        {t(
          "Excerpt only. No hidden turns or branches were captured.",
          "Solo estratto. Non sono inclusi turni nascosti o rami alternativi.",
        )}
      </div>{/if}
    {#if report.warnings.length}<details>
        <summary>
          {report.warnings.length}
          {t("import notes", "note di importazione")}
        </summary>{#each report.warnings as note}<p>{note}</p>{/each}
      </details>{/if}
    <fieldset disabled={busy} class="workspace">
      <section class="panel reader">
        <nav>
          {#each [["tree", t("Tree", "Albero")], ["path", t("Active path", "Percorso attivo")], ["compare", t("Compare", "Confronta") + " (" + comparison.length + ")"]] as tab}
            <button
              class={{ chosen: view === tab[0] }}
              onclick={() => setView(tab[0])}
            >
              {tab[1]}
            </button>
          {/each}
        </nav>
        {#if view === "compare"}
          <p>
            {t(
              "Mark two messages with ⇄ in the tree.",
              "Seleziona due messaggi con ⇄ nell’albero.",
            )}
          </p>
          <div class="compare">
            {#each comparison.map((id) => tree!.map.get(id)!) as m}<article>
                <strong>{m.originalRole ?? m.role}</strong>
                <pre>{body(m)}</pre>
              </article>{/each}
          </div>
        {:else}
          <p class="hint">
            {t(
              "◎ sets the active endpoint. ⇄ pins a reply for comparison.",
              "◎ imposta la fine del percorso attivo. ⇄ fissa una risposta da confrontare.",
            )}
          </p>
          {#each rowList.slice(offset, offset + pageSize) as { m, depth }, i}
            <article
              class={{
                active: active === m.id,
                muted: !included.has(m.id) && !raw && !allChats,
              }}
              style:margin-left={Math.min(depth, 6) * 14 + "px"}
            >
              <div class="row">
                {#if !raw && !allChats && (mode === "messages" || (mode === "branches" && !m.childrenIds.length))}
                  <input
                    type="checkbox"
                    aria-label={t("Include", "Includi") +
                      " " +
                      (i + offset + 1)}
                    checked={checked.includes(m.id)}
                    onchange={() => toggle(m.id)}
                  />
                {/if}
                <strong>{depth ? "↳ " : ""}{m.originalRole ?? m.role}</strong>
                {#if m.childrenIds.length > 1}<small>
                    ⑂ {m.childrenIds.length}
                  </small>{/if}
                {#if m.id === active}<small class="local">
                    {t("Active", "Attivo")}
                  </small>{/if}
                <button
                  aria-label={t("Compare", "Confronta") +
                    " " +
                    (i + offset + 1)}
                  aria-pressed={comparison.includes(m.id)}
                  class={{ chosen: comparison.includes(m.id) }}
                  onclick={() => compare(m.id)}
                >
                  ⇄
                </button>
                <button
                  aria-label={t("Set active", "Attiva") +
                    " " +
                    (i + offset + 1)}
                  onclick={() => setActive(m)}
                >
                  ◎
                </button>
              </div>
              <pre>{body(m)}</pre>
            </article>
          {/each}
          {#if rowList.length > pageSize}<div class="actions">
              <button
                disabled={offset === 0}
                onclick={() => (offset -= pageSize)}
              >
                ←
              </button>{offset + 1} / {rowList.length}<button
                disabled={offset + pageSize >= rowList.length}
                onclick={() => (offset += pageSize)}
              >
                →
              </button>
            </div>{/if}
        {/if}
      </section>
      <aside class="panel">
        <div class="kicker">{t("EXPORT", "ESPORTAZIONE")}</div>
        <label>
          {t("Format", "Formato")}<select bind:value={format}>
            {#each formats as f}<option>{f}</option>{/each}
          </select>
        </label>
        {#if raw}
          <p class="notice">
            {t(
              "Original file, including ALL chats, private metadata and attachments. Selection ignored.",
              "File originale con TUTTE le chat, metadati privati e allegati. Selezione ignorata.",
            )}
          </p>
        {:else}
          {#if format === "ZIP"}
            <label class="check">
              <input type="checkbox" bind:checked={bulk} />{t(
                "Entire input, all chats and paths",
                "Intero file, tutte le chat e i rami",
              )}
            </label>
            <label class="check">
              <input type="checkbox" bind:checked={separate} />{t(
                "One JSON per path",
                "Un JSON per percorso",
              )}
            </label>
          {/if}
          {#if !allChats}
            <label>
              {t("Include", "Includi")}
              <select
                disabled={linear}
                value={mode}
                onchange={(e) => {
                  scope = e.currentTarget.value as Scope;
                  checked = [];
                  setView("tree");
                }}
              >
                <option value="all">{t("All branches", "Tutti i rami")}</option>
                <option value="active">
                  {t("Active path", "Percorso attivo")}
                </option>
                <option value="branches">
                  {t("Selected paths", "Percorsi selezionati")}
                </option>
                <option value="messages">
                  {t("Selected messages", "Messaggi selezionati")}
                </option>
              </select>
            </label>
            {#if mode === "messages"}<small>
                {t(
                  "Excluded parents become gaps. Their children start new roots.",
                  "Se escludi un genitore i figli diventano nuove radici.",
                )}
              </small>{/if}
            {#if mode === "branches"}<small>
                {t(
                  "Check endpoints to include their full paths.",
                  "Spunta le estremità per includere i percorsi completi.",
                )}
              </small>{/if}
            {#if !included.has(active) && messages.length}<small>
                {t(
                  "Last included message becomes active.",
                  "Diventa attivo l’ultimo messaggio incluso.",
                )}
              </small>{/if}
          {/if}
          <label>
            {t("Metadata", "Metadati")}<select bind:value={essential}>
              <option value={false}>Standard</option><option value={true}>
                Essential
              </option>
            </select>
          </label>
          <small>
            {linear
              ? t(
                  "One text path. Dates and models omitted.",
                  "Un percorso testuale. Date e modelli esclusi.",
                )
              : essential
                ? t(
                    "No original title, models or dates.",
                    "Senza titolo originale, modelli o date.",
                  )
                : t(
                    "Title, models and dates when available.",
                    "Titolo, modelli e date se disponibili.",
                  )}
          </small>
          <p>
            {t(
              "Text only. Attachments excluded. Check sensitive or hidden content.",
              "Solo testo. Allegati esclusi. Controlla contenuti sensibili o nascosti.",
            )}
          </p>
          <b>
            {allChats
              ? report.chats.length + " chat"
              : messages.length +
                " / " +
                tree.rows.length +
                " " +
                t("messages", "messaggi")}
          </b>
          <button
            disabled={!messages.length && !allChats}
            onclick={() => generate(false)}
          >
            {t("Check & preview", "Verifica e anteprima")}
          </button>
        {/if}
        <button
          class="primary"
          disabled={!raw && !messages.length && !allChats}
          onclick={() => generate(true)}
        >
          {raw
            ? t("Save original", "Salva originale")
            : format === "PDF"
              ? t("Print / Save PDF", "Stampa / Salva PDF")
              : t("Export", "Esporta")} <span>↓</span>
        </button>
        {#if status}<small role="status">{status}</small>{/if}
      </aside>
    </fieldset>
    {#if preview}<section class="panel preview">
        <h2>
          {format === "PDF"
            ? (output?.title ?? "Conversation")
            : t("Output preview", "Anteprima output")}
        </h2>
        <pre>{preview}</pre>
      </section>{/if}
  {/if}
</main>
