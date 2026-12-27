use super::*;
use std::io::{Cursor, Read};
fn read(r: impl Read, budget: &mut u64) -> Result<Vec<u8>> {
    let mut b = vec![];
    r.take(*budget + 1).read_to_end(&mut b)?;
    ensure!(b.len() as u64 <= *budget, messages::BATCH_BYTES);
    *budget -= b.len() as u64;
    Ok(b)
}
pub(super) fn is_lines(name: &str) -> bool {
    name.ends_with(".jsonl") || name.ends_with(".ndjson")
}
impl Session {
    pub(super) fn load(&mut self, path: &str, md: bool, out: &mut Vec<Conversation>) -> Result<()> {
        let budget = &mut self.limits.bytes;
        use std::os::unix::fs::OpenOptionsExt;
        let f = std::fs::File::options()
            .read(true)
            .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
            .open(path)
            .context(messages::OPEN_FILE)?;
        let meta = f.metadata()?;
        ensure!(
            meta.is_file() && meta.len() <= *budget,
            messages::REGULAR_FILE
        );
        let data = read(f, budget)?;
        self.decode_file(path, data, md, out)
    }

    pub(super) fn decode_file(
        &mut self,
        path: &str,
        data: Vec<u8>,
        md: bool,
        out: &mut Vec<Conversation>,
    ) -> Result<()> {
        let lower = path.to_lowercase();
        if !lower.ends_with(".zip") {
            let text = lower.ends_with(".md") || lower.ends_with(".txt");
            ensure!(
                text || (!md && (lower.ends_with(".json") || is_lines(&lower))),
                messages::EXTENSIONS
            );
            return self.document(path, &data, text, out);
        }
        // Bound central directory work before allocating archive entries.
        let (pos, tail) = data
            .windows(4)
            .enumerate()
            .rev()
            .take(65558)
            .find_map(|(i, w)| {
                if w != b"PK\x05\x06" {
                    return None;
                }
                let end = data.get(i..)?;
                if end.len() < 22
                    || end.len() != 22 + u16::from_le_bytes([end[20], end[21]]) as usize
                {
                    return None;
                }
                Some((i, end))
            })
            .context(messages::TRUNCATED_ZIP)?;
        let entries = u16::from_le_bytes([tail[10], tail[11]]) as usize;
        ensure!(
            entries <= 10000
                && tail[4..8] == [0; 4]
                && tail[8..10] == tail[10..12]
                && (pos < 20 || &data[pos - 20..pos - 16] != b"PK\x06\x07"),
            messages::ZIP_LIMITS
        );
        let mut z = zip::ZipArchive::new(Cursor::new(data)).context(messages::UNREADABLE_ZIP)?;
        ensure!(
            z.len() == entries && !z.has_duplicate_names(),
            messages::DUPLICATE_ENTRIES
        );
        let mut raw = vec![];
        let mut official = vec![];
        let mut generic = vec![];
        let mut docs = vec![];
        for i in 0..z.len() {
            let e = z.by_index_raw(i)?;
            ensure!(
                e.name()?.len() <= 4096
                    && !e.name()?.starts_with('/')
                    && !e.name()?.contains([':', '\0'])
                    && !e.name()?.split('/').any(|s| s == "..")
                    && e.enclosed_name().is_some()
                    && !e.name()?.contains('\\')
                    && !e.is_symlink(),
                messages::unsafe_path(i + 1)
            );
            let name = e.name()?.to_lowercase();
            let b = name.rsplit('/').next().unwrap_or(&name);
            if b == "raw.json" {
                raw.push(i)
            } else if b == "conversations.json"
                || (b.starts_with("conversations-")
                    && b.ends_with(".json")
                    && b[14..b.len() - 5].parse::<u32>().is_ok())
            {
                official.push(i)
            } else if b.ends_with(".md") || b.ends_with(".txt") {
                docs.push(i)
            } else if (b.ends_with(".json") || is_lines(b))
                && ![
                    "metadata.json",
                    "manifest.json",
                    "_capabilities.json",
                    "project-index.json",
                    "index.json",
                ]
                .contains(&b)
                && !b.ends_with(".metadata.json")
            {
                generic.push(i)
            }
        }
        ensure!(
            md || raw.is_empty() || official.is_empty(),
            messages::MIXED_EXPORTS
        );
        if !md && (!official.is_empty() || !raw.is_empty()) && !generic.is_empty() {
            self.note(messages::skipped_json(generic.len()));
        }
        let (selected, text) = if md {
            (docs, true)
        } else if !official.is_empty() {
            (official, false)
        } else if !raw.is_empty() {
            (raw, false)
        } else if !generic.is_empty() {
            (generic, false)
        } else {
            (docs, true)
        };
        ensure!(!selected.is_empty(), messages::EMPTY_ZIP);
        self.note(messages::selected_entries(selected.len(), z.len()));
        for i in selected {
            let budget = &mut self.limits.bytes;
            let e = z.by_index(i).context(messages::COMPRESSION)?;
            let name = e.name()?.into_owned();
            ensure!(
                e.size() <= *budget
                    && e.size()
                        <= e.compressed_size()
                            .saturating_mul(300)
                            .saturating_add(1048576),
                messages::zip_ratio(name)
            );
            let expected = e.size();
            let mut limit = expected.min(*budget);
            let bytes = read(e, &mut limit).context(messages::CORRUPT_ZIP)?;
            ensure!(bytes.len() as u64 == expected, messages::INCOMPLETE_MEMBER);
            *budget -= expected;
            self.document(&name, &bytes, text, out)
                .with_context(|| messages::entry(name))?;
        }
        Ok(())
    }
}
