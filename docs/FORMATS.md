# Input formats

| Source | Accepted input | Conversion |
|---|---|---|
| ChatGPT / AI Archive | Single mapping object, array of mapping objects, raw.json, conversations.json or numbered conversations-000.json files | Rebuild parent links, sibling order, active path and alternative branches |
| ChatTransit v1 | Single native document or array of documents | Rebuild branches in array order and preserve the active endpoint |
| Generic JSON | Array of messages, object with messages, or array of such objects | Linear conversation in input order |
| JSON Lines | .jsonl or .ndjson, one supported conversation per nonblank line | Each record is independent. See [sample](../fixtures/sample.jsonl) |
| Markdown / TXT | UTF-8, optional BOM | One verbatim user message by default. An initial H1 supplies the title |
| Structured Markdown | Explicit signature below | Multiple turns, fenced code protected |
| ZIP | Store or Deflate | Read selected members in memory without extracting paths |

Minimal generic JSON, also available as [a complete example](../fixtures/generic.json).

```json
{"title":"Example","messages":[
  {"role":"user","content":"Hello"},
  {"role":"assistant","content":"Hi","model":"demo","timestamp":1700000001}
]}
```

The title, created_at and updated_at are optional. Message content must be a string. Optional timestamp uses Unix seconds, model is accepted for assistant messages only. Unknown generic fields are rejected to avoid flattening an unsupported tree. Duplicate keys, including escaped equivalents, stop conversion with a line and column. Nested provider-specific content arrays require a separate adapter.

For explicitly labelled Markdown, place this signature on the first line followed by an H1. Exact markers outside backtick or tilde fences start turns. The aliases `## Prompt:` and `## Response:` are accepted. The original signature from version 1.3.0 remains supported. Without a recognized signature even exact headings remain literal. Use JSON for literal marker lines inside a structured turn.

```markdown
<!-- chattransit:v1 -->
# Example
## user
Hello
## assistant
Hi
```

## What changes

- Open WebUI receives user and assistant roles. Other supported roles (system, tool, developer) become labelled assistant messages with an originalRole field. Empty structural system nodes are skipped. Hidden source text can become visible. Attachments, image objects, tool execution state, folders and private provider metadata are excluded. Empty content may become a placeholder.
- ChatGPT text parts are joined with line breaks. Missing active node selects the last reachable message with a warning. Fractional seconds are truncated. Open WebUI may supply the import time for missing dates. Model names are hints, with chatgpt as fallback.
- Each user turn uses the model of its reply on the active path. Elsewhere the first reply in source order supplies the model. Labelled tool and system turns are skipped when finding a reply. Unanswered prompts inherit the preceding assistant model on that branch, falling back to `chatgpt`.
- Duplicate warnings compare the ordered message tree, roles and text within a batch. Titles, timestamps, model names, active selection and message IDs are excluded from the comparison. The first eight matching pairs are listed by chat number. Review them before importing. No conversation is removed.
- In automatic ZIP mode official conversations or raw files take priority, followed by other JSON, then text. Mixing official and raw members requires separate files. Known index and metadata files are skipped. Text mode selects all MD/TXT entries and can include repeated branch transcripts. No automatic deduplication.
- Limits per run include 256 files, 128 MiB of inputs including selected decompressed bytes, 5,000 chats and 100,000 output messages. Each chat allows 20,000 nodes. The JSON validation pass limits nesting to 64 levels, values to 1.5 million per batch, collections to 20,000 entries, keys to 4 KiB and strings to 8 MiB. Individual text documents are limited to 8 MiB. Diagnostics are capped at 128 entries with a truncation notice. ZIP64, split archives, unsafe member paths, symbolic links, more than 10,000 entries and extreme compression ratios are rejected. For a large official export, select the individual conversation files in smaller groups. RAM use can exceed input size. These checks do not provide a sandbox for hostile data.

## ChatTransit JSON v1

```json
{
  "format": "chattransit",
  "version": 1,
  "active": "m3",
  "messages": [
    {"id":"m1","parent":null,"role":"user","content":"Which route?"},
    {"id":"m2","parent":"m1","role":"assistant","content":"Take the train."},
    {"id":"m3","parent":"m1","role":"assistant","content":"Try the ferry."}
  ]
}
```

IDs are unique within the conversation. Each parent must be an existing ID or explicit null. Multiple roots represent independent excerpts. The order of siblings follows the message array. The active ID must exist. Optional conversation fields are `title`, `created_at` and `updated_at`. Each message may have a `timestamp`, and assistant messages may have a `model`. Dates are Unix seconds. Unknown fields, dangling links, cycles and unsupported versions are rejected.
