use serde_json::Value;
use std::{
    fs,
    io::Write,
    os::unix::fs::{symlink, PermissionsExt},
    process::{Command, Stdio},
};
fn executable() -> Command {
    let path = env!("CARGO_BIN_EXE_chattransit");
    if let Some(emulator) = std::env::var_os("CHATTRANSIT_TEST_EMULATOR") {
        let mut c = Command::new(emulator);
        c.arg(path);
        c
    } else {
        Command::new(path)
    }
}
fn run(args: &[&str]) -> std::process::Output {
    executable().args(args).output().unwrap()
}
fn zip(path: &std::path::Path, items: &[(&str, &[u8])]) {
    let mut writer = zip::ZipWriter::new(fs::File::create(path).unwrap());
    for (name, data) in items {
        writer
            .start_file(*name, zip::write::SimpleFileOptions::default())
            .unwrap();
        writer.write_all(data).unwrap();
    }
    writer.finish().unwrap();
}
#[test]
fn official() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("o.zip");
    let data = format!("[{}]", include_str!("../fixtures/raw.json"));
    zip(
        &p,
        &[
            ("conversations-000.json", data.as_bytes()),
            ("conversations-001.json", data.as_bytes()),
            ("user.json", b"{}"),
        ],
    );
    assert_eq!(
        chattransit::batch(&[p.display().to_string()], false)
            .unwrap()
            .len(),
        2
    );
}
#[test]
fn unsafe_zip() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("bad.zip");
    for (n, b) in [
        ("../escape.md", vec![1]),
        ("/abs.md", vec![1]),
        ("C:/drive.md", vec![1]),
        ("folder/../file.md", vec![1]),
        ("x.md", vec![65; 3000000]),
    ] {
        zip(&p, &[(n, &b)]);
        assert!(!run(&["--check", p.to_str().unwrap()]).status.success())
    }
    fs::write(&p, "PK").unwrap();
    assert!(!run(&["--check", p.to_str().unwrap()]).status.success());
}
#[test]
fn invalid() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("bad.json");
    let o = d.path().join("x.json");
    for x in [
        r#"[{"role":"bot","content":"oops"}]"#,
        r#"{"messages":[{"role":"user","content":"x","parent":"z"}]}"#,
        r#"[{"role":"user","content":"x","timestamp":1700000000000}]"#,
        "null",
        "[",
        "{}",
    ] {
        fs::write(&p, x).unwrap();
        assert!(!run(&[
            "-o",
            o.to_str().unwrap(),
            "fixtures/raw.json",
            p.to_str().unwrap()
        ])
        .status
        .success());
        assert!(!o.exists())
    }
}
#[test]
fn generic() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("list.json");
    fs::write(&p, r#"[{"role":"user","content":"🌱"}]"#).unwrap();
    assert!(run(&["--check", p.to_str().unwrap()]).status.success());
}
#[test]
fn safe_paths() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("original.json");
    let link = d.path().join("link.json");
    fs::write(&p, "unchanged").unwrap();
    symlink(&p, &link).unwrap();
    for f in [&p, &link] {
        assert!(!run(&["-o", f.to_str().unwrap(), "fixtures/raw.json"])
            .status
            .success())
    }
    assert_eq!(fs::read_to_string(&p).unwrap(), "unchanged");
    assert!(!run(&["--check", link.to_str().unwrap()]).status.success())
}
#[test]
fn tui() {
    let d = tempfile::tempdir().unwrap();
    let dest = d.path().join("con spazi.json");
    let mut c = executable()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    writeln!(
        c.stdin.take().unwrap(),
        "1\nfixtures/roles.md\nfixtures/chat.md\nfixtures/generic.json\n\n{}\ns",
        dest.display()
    )
    .unwrap();
    assert!(c.wait().unwrap().success());
    assert_eq!(
        fs::metadata(&dest).unwrap().permissions().mode() & 0o777,
        0o600
    );
    let v: Value = serde_json::from_slice(&fs::read(dest).unwrap()).unwrap();
    assert_eq!(v[0]["chat"]["messages"].as_array().unwrap().len(), 2);
    assert_eq!(
        v[0]["chat"]["messages"][1]["content"],
        "~~~text\n## user\n~~~\n"
    );
    assert_eq!(v[1]["chat"]["messages"].as_array().unwrap().len(), 1);
    assert_eq!(v[2]["chat"]["messages"][1]["model"], "demo");
}
#[test]
fn prompt_response() {
    let dir = tempfile::tempdir().unwrap();
    let f = dir.path().join("prompt.md");
    let data="<!-- chattransit:v1 -->\r\n# Test\r\n## Prompt:\r\nTesto\r\n## Response:\r\n\x60\x60\x60rust\r\n## Prompt:\r\n";
    fs::write(&f, data).unwrap();
    assert!(chattransit::batch(&[f.display().to_string()], false).is_err());
    fs::write(&f, format!("{data}\x60\x60\x60")).unwrap();
    let v = chattransit::batch(&[f.display().to_string()], false).unwrap();
    assert_eq!(v[0]["chat"]["messages"][1]["role"], "assistant");
    assert_eq!(v[0]["chat"]["messages"].as_array().unwrap().len(), 2);
}
#[test]
fn large_and_binary() {
    let dir = tempfile::tempdir().unwrap();
    let f = dir.path().join("big.txt");
    fs::File::create(&f).unwrap().set_len(129 << 20).unwrap();
    assert!(!run(&["--check", f.to_str().unwrap()]).status.success());
    fs::write(&f, [0xff, 0xfe]).unwrap();
    assert!(!run(&["--check", f.to_str().unwrap()]).status.success());
}
#[test]
fn strict_validation() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("dup.json");
    for text in [
        r#"{"messages":[],"messages":[]}"#,
        r#"[{"role":"assistant","content":"1","cont\u0065nt":"2"}]"#,
        r#"{"a":{"b":1,"b":2}}"#,
    ] {
        fs::write(&path, text).unwrap();
        let r = run(&["--check", path.to_str().unwrap()]);
        let err = String::from_utf8_lossy(&r.stderr);
        assert!(
            !r.status.success()
                && err.contains("duplicate")
                && err.contains("column")
                && err.contains("dup.json"),
            "{err}"
        )
    }
}
#[test]
fn generated_limits() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("generated.json");
    for (s, reason) in [
        (format!("{}0{}", "[".repeat(67), "]".repeat(67)), "levels"),
        (serde_json::to_string(&vec![0; 20001]).unwrap(), "20000"),
        (format!("[\"{}\"]", "z".repeat(8388609)), "8 MiB"),
    ] {
        fs::write(&p, s).unwrap();
        let r = run(&["--check", p.to_str().unwrap()]);
        assert!(!r.status.success() && String::from_utf8_lossy(&r.stderr).contains(reason))
    }
}
#[test]
fn truncation_sweep() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("cut.json");
    let full = include_bytes!("../fixtures/generic.json");
    for i in 0..full.len() - 2 {
        fs::write(&p, &full[..i]).unwrap();
        assert!(chattransit::batch(&[p.display().to_string()], false).is_err())
    }
}
#[test]
fn json_lines() {
    let d = tempfile::tempdir().unwrap();
    let f = d.path().join("messages.ndjson");
    let data = include_bytes!("../fixtures/sample.jsonl");
    fs::write(&f, data).unwrap();
    assert_eq!(
        chattransit::batch(&[f.display().to_string()], false)
            .unwrap()
            .len(),
        2
    );
    let z = d.path().join("lines.zip");
    zip(&z, &[("folder/a.jsonl", data)]);
    assert_eq!(
        chattransit::batch(&[z.display().to_string()], false)
            .unwrap()
            .len(),
        2
    );
    fs::write(&f, [data.as_slice(), b"{bad"].concat()).unwrap();
    let r = run(&["--check", f.to_str().unwrap()]);
    assert!(!r.status.success() && String::from_utf8_lossy(&r.stderr).contains("JSONL line 3"));
}
#[test]
fn language_and_portability() {
    let dir = tempfile::tempdir().unwrap();
    let mut results = vec![];
    for lang in ["en", "it"] {
        let path = dir.path().join(format!("{lang}.json"));
        let run = run(&[
            "--lang",
            lang,
            "-o",
            path.to_str().unwrap(),
            "fixtures/branches.json",
        ]);
        assert!(run.status.success());
        assert!(
            String::from_utf8_lossy(&run.stdout).contains(if lang == "it" {
                "Salvato"
            } else {
                "Saved"
            })
        );
        results.push(fs::read(path).unwrap());
    }
    assert_eq!(results[0], results[1]);
    assert!(!run(&["--lang", "unknown"]).status.success());
}
#[test]
fn generated_trees() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("tree.json");
    let mut seed = 17483u32;
    for count in 2..=81 {
        let mut tree = serde_json::json!({});
        for i in 0..count {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let parent = (i > 0).then(|| format!("id{}", seed % i));
            let id = format!("id{i}");
            tree[&id] = serde_json::json!({"parent":parent,"children":[],"message":{"author":{"role":if i==0{"user"}else{"assistant"}},"content":{"parts":[format!("node {i}")]}}});
            if let Some(p) = parent {
                tree[p]["children"]
                    .as_array_mut()
                    .unwrap()
                    .push(Value::String(id));
            }
        }
        let mut input = serde_json::json!({"mapping":tree,"current_node":format!("id{}",count-1)});
        fs::write(&path, input.to_string()).unwrap();
        let out = chattransit::batch(&[path.display().to_string()], false).unwrap();
        let hist = &out[0]["chat"]["history"];
        assert_eq!(hist["currentId"], input["current_node"]);
        for (k, v) in tree.as_object().unwrap() {
            assert_eq!(hist["messages"][k]["childrenIds"], v["children"]);
            assert_eq!(hist["messages"][k]["parentId"], v["parent"]);
        }
        input["mapping"]["id0"]["children"]
            .as_array_mut()
            .unwrap()
            .push(Value::String("missing".into()));
        fs::write(&path, input.to_string()).unwrap();
        assert!(chattransit::batch(&[path.display().to_string()], false).is_err());
    }
}
#[test]
fn concurrent_saves() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("shared.json");
    let jobs: Vec<_> = (0..8)
        .map(|_| {
            let p = out.clone();
            std::thread::spawn(move || {
                run(&["-o", p.to_str().unwrap(), "fixtures/demo.zip"])
                    .status
                    .success()
            })
        })
        .collect();
    assert_eq!(
        jobs.into_iter()
            .map(|j| j.join().unwrap())
            .filter(|x| *x)
            .count(),
        1
    );
    let parsed: Value = serde_json::from_slice(&fs::read(out).unwrap()).unwrap();
    assert_eq!(parsed.as_array().unwrap().len(), 2);
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn legacy_header() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("legacy.md");
    let source = include_str!("../fixtures/roles.md");
    let parse = |data: &str| {
        fs::write(&path, data).unwrap();
        chattransit::batch(&[path.display().to_string()], false).unwrap()
    };
    for ending in ["\n", "\r\n"] {
        let expected = parse(&source.replace("\n", ending));
        let old = source
            .replace("chattransit:v1", "ponte:v1")
            .replace("\n", ending);
        assert_eq!(expected, parse(&old));
    }
}

#[test]
fn help_lists_the_same_switches_in_both_languages() {
    for lang in ["en", "it"] {
        let output = run(&["--lang", lang, "--help"]);
        assert!(output.status.success());
        let help = String::from_utf8(output.stdout).unwrap();
        for flag in [
            "--lang en|it",
            "--simple",
            "--md",
            "-o ",
            "--check",
            "--help",
            "--version",
        ] {
            assert!(help.contains(flag), "{lang}: {flag}");
        }
    }
}

#[test]
fn independent_reports_preserve_the_same_import() {
    use chattransit::{convert_files, Language};
    let files = ["fixtures/chat.md".to_string()];
    let it = convert_files(&files, false, Language::Italian).unwrap();
    let en = convert_files(&files, false, Language::English).unwrap();
    assert!(it.warnings[0].contains("trascrizione integrale"));
    assert!(en.warnings[0].contains("verbatim transcript"));
    assert_eq!(it.warnings.len(), en.warnings.len());
    assert_eq!(
        serde_json::to_value(&it.chats).unwrap(),
        serde_json::to_value(&en.chats).unwrap()
    );
    assert_eq!(en.chats[0].chat.history.leaves(), 1);
    let next = convert_files(&["fixtures/generic.json".into()], false, Language::English).unwrap();
    assert!(next.warnings.iter().all(|note| !note.contains("chat.md")));
}

#[test]
fn typed_history_preserves_root_and_omits_absent_fields() {
    let chat = &chattransit::batch(&["fixtures/branches.json".into()], false).unwrap()[0]["chat"];
    let history = &chat["history"];
    let user = &history["messages"]["u"];
    assert_eq!(user.get("parentId"), Some(&Value::Null));
    assert!(user.get("model").is_none());
    assert!(user.get("originalRole").is_none());
    assert_eq!(user["childrenIds"], serde_json::json!(["a", "b"]));
    assert_eq!(history["currentId"], "a");
    assert_eq!(chat["messages"][1], history["messages"]["a"]);
}

#[test]
fn native_siblings_follow_input_order_even_before_parent() {
    let v = serde_json::json!({"format":"chattransit","version":1,"active":"b","messages":[
        {"id":"z","parent":"root","role":"assistant","content":"Z"},
        {"id":"b","parent":"root","role":"assistant","content":"B"},
        {"id":"root","parent":null,"role":"user","content":"Q"}
    ]});
    let parse = |v: &Value| {
        chattransit::convert_bytes(
            "test.json",
            serde_json::to_vec(v).unwrap(),
            chattransit::Language::English,
        )
    };
    let chat = &parse(&v).unwrap().chats[0].chat;
    assert_eq!(chat.history.messages["root"].children_ids, ["z", "b"]);
    assert_eq!(chat.messages[1].content, "B");
    for (field, val) in [
        ("active", serde_json::json!("missing")),
        ("version", serde_json::json!(2)),
        ("title", serde_json::json!(false)),
    ] {
        let mut bad = v.clone();
        bad[field] = val;
        assert!(parse(&bad).is_err());
    }
    for (field, val) in [("parent", "missing"), ("parent", "z"), ("id", "b")] {
        let mut bad = v.clone();
        bad["messages"][0][field] = serde_json::json!(val);
        assert!(parse(&bad).is_err());
    }
}
#[test]
fn native_selection_can_have_multiple_roots() {
    let result = chattransit::convert_bytes(
        "excerpt.json",
        br#"{"format":"chattransit","version":1,"active":"b","messages":[
        {"id":"root-0","parent":null,"role":"user","content":"one"},
        {"id":"b","parent":null,"role":"assistant","content":"two"}]}"#
            .to_vec(),
        chattransit::Language::Italian,
    )
    .unwrap();
    let chat = &result.chats[0].chat;
    assert_eq!(chat.history.messages.len(), 2);
    assert_eq!(chat.messages.len(), 1);
    assert_eq!(chat.messages[0].id, "b");
}
