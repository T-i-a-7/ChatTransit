//! Interface text and diagnostics shared by the library and terminal.

// Conversation tree
pub const DUPLICATE: &str = "Possible duplicate";
pub fn duplicate_notice(pairs: &[(usize, usize)]) -> String {
    let list = pairs
        .iter()
        .take(8)
        .map(|(a, b)| format!("{a} and {b}"))
        .collect::<Vec<_>>()
        .join(", ");
    let more = if pairs.len() > 8 {
        format!(" (+{} more)", pairs.len() - 8)
    } else {
        String::new()
    };
    format!("{DUPLICATE} chats · {list}{more}. Matching turns and branches. All copies kept.")
}

pub const TRUNCATED: &str = "More notices omitted, check files separately";
pub const MISSING_MAPPING: &str = "missing mapping, export raw JSON";
pub const NODE_LIMIT: &str = "more than 20000 nodes in conversation";
pub const INVALID_DATE: &str = "invalid conversation date";
pub const MISSING_DATE: &str = "Missing date, Open WebUI may use import time";
pub const INVALID_TITLE: &str = "ChatGPT title must be text";
pub const INVALID_ID: &str = "invalid ID";
pub const INCOMPLETE_NODE: &str = "incomplete node or ID too long";
pub const MISSING_ROLE: &str = "missing role";
pub const INVALID_ROLE: &str = "invalid role";
pub const INVALID_MESSAGE_DATE: &str = "invalid message date";
pub const NUL_TEXT: &str = "Open WebUI does not support NUL in text";
pub const MODEL_LIMIT: &str = "too many models or model name too long";
pub const NO_MESSAGES: &str = "no messages";
pub const SINGLE_ROOT: &str = "expected a single root";
pub const CYCLE: &str = "cycle or duplicate child";
pub const MISSING_CHILDREN: &str = "missing children";
pub const INVALID_CHILD: &str = "invalid child";
pub const RELATIONSHIP: &str = "inconsistent relationship";
pub const DISCONNECTED: &str = "disconnected nodes or cycle";
pub const FALLBACK_BRANCH: &str = "Active node missing or invalid, using last leaf";
pub const NUL_TITLE: &str = "NUL in title is unsupported";

// Batch
pub const CHAT_LIMIT: &str = "more than 5000 chats";
pub const TEXT_LIMIT: &str = "text exceeds 8 MiB";
pub const UTF8: &str = "convert text to UTF-8";
pub const EMPTY_MARKDOWN: &str = "empty Markdown";
pub const MESSAGE_LIMIT: &str = "too many messages";
pub const VERBATIM: &str =
    "Text: verbatim transcript as one user message, no inferred roles or dates";
pub const INVALID_JSON: &str = "invalid JSON, check the reported position";
pub const BATCH_NODES: &str = "over 100000 nodes, split the batch";
pub const BATCH_BYTES: &str = "batch exceeds 128 MiB";
pub const FILE_LIMIT: &str = "maximum 256 files";
pub const NO_INPUT: &str = "no input";
pub const BATCH_MESSAGES: &str = "over 100000 messages, split the batch";
pub const EMPTY_JSONL: &str = "empty JSONL";

// Files and archives
pub const OPEN_FILE: &str = "check path and permissions, symlinks excluded";
pub const REGULAR_FILE: &str = "expected a regular file within the 128 MiB batch limit";
pub const EXTENSIONS: &str = "use .md, .txt, .json, .jsonl, .ndjson or .zip in the correct mode";
pub const TRUNCATED_ZIP: &str = "truncated or unrecognized ZIP";
pub const ZIP_LIMITS: &str = "ZIP64, multi-disk or more than 10000 entries";
pub const UNREADABLE_ZIP: &str = "unreadable or incomplete ZIP";
pub const DUPLICATE_ENTRIES: &str = "duplicate ZIP entries or inconsistent count";
pub const MIXED_EXPORTS: &str = "separate the two exports in this archive";
pub const EMPTY_ZIP: &str = "no compatible files in ZIP";
pub const COMPRESSION: &str = "unsupported compression or encrypted archive";
pub const CORRUPT_ZIP: &str = "corrupt ZIP data or inconsistent size";
pub const INCOMPLETE_MEMBER: &str = "incomplete ZIP member";

// Input formats
pub const NATIVE_VERSION: &str = "Unsupported ChatTransit format or version";
pub const EXPECTED_OBJECT: &str = "expected a JSON object";
pub const TIMESTAMP: &str = "invalid timestamp, use Unix seconds";
pub const TITLE_TYPE: &str = "title must be text";
pub const EXPECTED_MESSAGES: &str = "expected messages or ChatGPT mapping";
pub const MESSAGE_COUNT: &str = "expected 1 to 20000 messages";
pub const ROLE_REQUIRED: &str = "missing role";
pub const MESSAGE_ARRAY: &str = "use a message array [{...}]";
pub const EMPTY_ARRAY: &str = "empty array";
pub const EXPECTED_HEADING: &str = "expected # Title on first line";
pub const BEFORE_ROLE: &str = "text before first role";
pub const UNCLOSED_FENCE: &str = "unclosed code block";
pub const MISSING_HEADINGS: &str = "missing ## user or ## assistant headings";

// JSON validation
pub const JSON_LIMITS: &str = "too many JSON values or more than 64 levels, split input";
pub const VALID_JSON: &str = "valid JSON value";
pub const JSON_STRING: &str = "text over 8 MiB or contains NUL";
pub const JSON_ARRAY: &str = "array exceeds 20000 elements";
pub const JSON_OBJECT: &str = "oversized object or key";
pub const DUPLICATE_KEY: &str = "duplicate JSON key, remove the duplicate";

// Command line
pub const CANCELLED: &str = "Input closed, conversion cancelled";
pub const ALREADY_SELECTED: &str = "Already selected";
pub const SELECTION_LIMIT: &str = "Limit of 256 files";
pub const MISSING_FILE: &str = "Missing or unsupported file. Enter a path without quotes.";
pub const LIST_LIMIT: &str = "Showing up to 10000 entries";
pub const BROWSE: &str = "BROWSE";
pub const NAVIGATION: &str = "n/p page · .. up · Enter done";
pub const NUMBER: &str = "Number";
pub const INVALID_PATH: &str = "Path is not UTF-8";
pub const UNAVAILABLE: &str = "Unavailable selection";
pub const JSON_FILENAME: &str = "use a .json filename";
pub const FOLDER: &str = "folder missing or not writable";
pub const SAVE_ERROR: &str = "cannot save, check permissions and use an unused name";
pub const PREVIEW: &str = "PREVIEW";
pub const MODES: &str =
    "1  Auto · JSON, JSONL, MD, TXT, ZIP\n2  Text only · MD and TXT including ZIP\nq  Quit";
pub const MODE: &str = "Mode [1]";
pub const CHOOSE_MODE: &str = "Choose 1, 2 or q";
pub const SOURCES: &str = "01  SOURCES";
pub const SOURCE_HELP: &str =
    "Path or directory · b browse\n- remove last · q quit\nEnter to check";
pub const DESTINATION: &str = "02  Output [openwebui.json] · - back";
pub const CONFIRM: &str = "Save [y/N] · p first message · - back";
pub const PATH_ENCODING: &str = "path is not UTF-8";
pub const HELP: &str = "ctransit · Convert local conversations to Open WebUI JSON

Usage
  ctransit                          Browse files and review chats
  ctransit --simple                 Use a line-based menu
  ctransit [--md] --check FILE ...  Validate and preview without writing
  ctransit [--md] -o NEW.json FILE ...  Export to a new file
  ctransit --help                   Show this help
  ctransit --version                Show the version

Input
  JSON, JSONL, NDJSON, Markdown, TXT or ZIP. Use --md before the
  action for text only, including MD and TXT members of ZIP archives.
  Use ./ for paths starting with a dash. Existing files are never replaced.

Examples
  ctransit --check export.zip
  ctransit -o chats.json raw.json notes.md
  ctransit --md -o text.json archive.zip";
pub const USAGE: &str = "See ctransit --help for usage and examples.";

// Shared review summary
pub fn overview(chats: &[crate::Conversation]) -> String {
    let count: usize = chats.iter().map(|c| c.chat.history.messages.len()).sum();
    let branched = chats.iter().filter(|c| c.chat.history.leaves() > 1).count();
    format!(
        "{} chats · {count} messages · {branched} branched",
        chats.len()
    )
}

// Terminal
pub const LARGE_DIRECTORY: &str = "Directory too large, use --simple";
pub const FILES_TITLE: &str = "01  Files";
pub const QUEUE: &str = "Queue";
pub const REVIEW: &str = "02  Review";
pub const DIAGNOSTICS: &str = "Diagnostics";
pub const SAVE: &str = "03  Save";
pub const TEXT: &str = "text";
pub const MOVE_FILES: &str = "↑↓ move  Enter open/mark  ← up";
pub const FILE_KEYS: &str = "v check  c queue  m mode  q quit";
pub const MOVE_QUEUE: &str = "↑↓ move   Del remove";
pub const QUEUE_KEYS: &str = "Esc files  v check  q quit";
pub const MOVE_CHAT: &str = "↑↓ chat  p preview  a notes";
pub const REVIEW_KEYS: &str = "Enter save  Esc files  q quit";
pub const DETAILS: &str = "Conversion details";
pub const SCROLL: &str = "↑↓ scroll";
pub const BACK: &str = "Esc back  q quit";
pub const OUTPUT_HINT: &str = "New JSON file · no overwrite";
pub const EDIT_PATH: &str = "Type path · Ctrl+U clear";
pub const CONFIRM_KEYS: &str = "Enter confirm   Esc cancel";
pub const ATTACHMENTS: &str = "  Attachments   excluded";
pub const MISSING: &str = "missing";
pub const EMPTY: &str = "No items";
pub const MINIMUM: &str = "Minimum 35×9";
pub const QUIT: &str = "Esc to quit";
pub const EXCLUDED: &str = "Attachments and internal metadata excluded";
pub const CORRECT_FILE: &str = "Remove file with Del or fix it and press v";
pub const MAXIMUM_FILES: &str = "Maximum 256 files";

pub fn prefer_parts(id: impl std::fmt::Debug) -> String {
    format!("Node {id:?} · parts and text both present, using parts")
}

pub fn labelled_role(role: impl std::fmt::Debug) -> String {
    format!("Warning: role {:?} stored as labelled assistant", role)
}

pub fn omitted_content(omitted: impl std::fmt::Display) -> String {
    format!("Warning: {omitted} instances of attachments, non-text or empty content")
}

pub fn file_summary(path: impl std::fmt::Debug, count: impl std::fmt::Display) -> String {
    format!("{path:?} · {} chats", count)
}

pub fn jsonl_line(line: impl std::fmt::Display) -> String {
    format!("JSONL line {}", line)
}

pub fn jsonl_record(line: impl std::fmt::Display) -> String {
    format!("JSONL line {}: expected one conversation per line", line)
}

pub fn unsafe_path(index: impl std::fmt::Display) -> String {
    format!("unsafe ZIP path at entry {}", index)
}

pub fn skipped_json(count: impl std::fmt::Display) -> String {
    format!(
        "ZIP · skipped {} secondary JSON files, open separately if they contain chats",
        count
    )
}

pub fn selected_entries(selected: impl std::fmt::Display, total: impl std::fmt::Display) -> String {
    format!(
        "ZIP · selected {} of {} entries, others excluded",
        selected, total
    )
}

pub fn zip_ratio(name: impl std::fmt::Debug) -> String {
    format!("excessive ZIP size or compression ratio for {name:?}")
}

pub fn entry(name: impl std::fmt::Debug) -> String {
    format!("entry {name:?}")
}

pub fn unknown_field(key: impl std::fmt::Debug) -> String {
    format!("unknown field {key:?}, see README")
}

pub fn message(no: impl std::fmt::Display) -> String {
    format!("message {no}")
}

pub fn unknown_role(no: impl std::fmt::Display) -> String {
    format!("message {no}, unknown role")
}

pub fn content_type(no: impl std::fmt::Display) -> String {
    format!("message {no}, content must be text")
}

pub fn assistant_model(no: impl std::fmt::Display) -> String {
    format!("message {no}, model only allowed for assistant")
}

pub fn selection(directory: impl std::fmt::Debug, count: impl std::fmt::Display) -> String {
    format!("{:?} · {} selected", directory, count)
}

pub fn saved(dest: impl std::fmt::Debug) -> String {
    format!("✓ Saved to {dest:?}\nOpen WebUI → Settings → Data Controls → Import Chats")
}

pub fn summary(
    title: impl std::fmt::Display,
    messages: impl std::fmt::Display,
    leaves: impl std::fmt::Display,
) -> String {
    format!("{} · messages {} · leaves {}", title, messages, leaves)
}

pub fn remaining(count: impl std::fmt::Display) -> String {
    format!("… {} more", count)
}

pub fn total(count: impl std::fmt::Display) -> String {
    format!(
        "{} chats · text only\nAttachments and internal metadata excluded.",
        count
    )
}

pub fn files(count: impl std::fmt::Display) -> String {
    format!("{} files", count)
}

pub fn retry(error: impl std::fmt::Display) -> String {
    format!("! {}\nRemove the last file with - or quit with q.", error)
}

pub fn selected(
    count: impl std::fmt::Display,
    mode: impl std::fmt::Display,
    directory: impl std::fmt::Display,
) -> String {
    format!("{} selected · {} · {}", count, mode, directory)
}

pub fn chat_row(
    index: usize,
    messages: impl std::fmt::Display,
    leaves: impl std::fmt::Display,
    title: impl std::fmt::Display,
) -> String {
    format!(
        "{:02}  {} msg  {} leaves  {}",
        index, messages, leaves, title
    )
}

pub fn review_counts(
    files: impl std::fmt::Display,
    chats: impl std::fmt::Display,
    notes: impl std::fmt::Display,
) -> String {
    format!("{} files · {} chats · {} notes", files, chats, notes)
}

pub fn active_path(messages: impl std::fmt::Display) -> String {
    format!("  ACTIVE PATH   {} messages", messages)
}

pub fn model(model: impl std::fmt::Display) -> String {
    format!("  Model         {model}")
}

pub fn last_role(role: impl std::fmt::Display) -> String {
    format!("  Last role     {}", role)
}

pub fn preview_text(text: impl std::fmt::Display) -> String {
    format!("Text · {}", text)
}

pub fn unix_time(timestamp: impl std::fmt::Display) -> String {
    format!("Text only · Unix time {}", timestamp)
}

pub fn saved_count(path: impl std::fmt::Debug, count: impl std::fmt::Display) -> String {
    format!("✓ Saved to {path:?} · {} chats", count)
}
