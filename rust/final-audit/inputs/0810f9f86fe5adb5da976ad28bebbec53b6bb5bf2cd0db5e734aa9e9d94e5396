use base64::{Engine, engine::general_purpose::STANDARD};
use domain::tool;
use serde_json::{Value, json};
use std::{fs, path::Path};

fn snapshot(root: &Path) -> Value {
    let mut data = serde_json::Map::new();
    for name in [
        "principles.md",
        "jargon-dictionary.json",
        "jargon-dictionary.js",
    ] {
        let file = root.join(name);
        let value = match fs::symlink_metadata(&file) {
            Ok(stat) => {
                let mut value = if stat.is_symlink() {
                    json!({"kind":"symlink","target":fs::read_link(&file).expect("fixture symlink").to_string_lossy()})
                } else if stat.is_dir() {
                    json!({"kind":"directory"})
                } else {
                    json!({"kind":"file"})
                };
                if !stat.is_dir()
                    && let Ok(bytes) = fs::read(file)
                {
                    value["base64"] = json!(STANDARD.encode(bytes));
                }
                value
            }
            Err(_) => json!({"kind":"missing"}),
        };
        data.insert(name.to_owned(), value);
    }
    Value::Object(data)
}

#[test]
fn actual_native_main_matches_recorded_stdout_stderr_errors_writes_and_bytes() {
    let prefix = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("rust root")
        .join("domain-reference/extract/file-cases");
    let clock: Value =
        serde_json::from_str(include_str!("../tooling/extract-files-rs/pinned.json"))
            .expect("recorded clock");
    let date =
        tool::utc_date_from_millis(clock["now_ms"].as_f64().expect("clock ms")).expect("UTC date");
    let mut count = 0;
    for line in include_str!("../tooling/extract-files-rs/cases.jsonl").lines() {
        let case: Value = serde_json::from_str(line).expect("untouched original fixture");
        if case.get("error").is_some() {
            continue;
        }
        let input = &case["args"][0];
        let root = Path::new(input["root"].as_str().expect("fixture root"));
        assert!(
            root.starts_with(&prefix),
            "tests may write only owned fixture roots"
        );
        if root.exists() {
            fs::remove_dir_all(root).expect("reset owned fixture");
        }
        fs::create_dir_all(root).expect("fixture directory");
        for (name, file) in input["files"].as_object().expect("seeded files") {
            let path = root.join(name);
            fs::create_dir_all(path.parent().expect("fixture parent"))
                .expect("create fixture parent");
            match file["kind"].as_str() {
                Some("directory") => fs::create_dir_all(path).expect("fixture directory"),
                Some("symlink") => {
                    std::os::unix::fs::symlink(file["target"].as_str().expect("link target"), path)
                        .expect("fixture symlink")
                }
                _ => {
                    let bytes = if let Some(data) = file["base64"].as_str() {
                        STANDARD.decode(data).expect("fixture base64")
                    } else {
                        file["text"]
                            .as_str()
                            .expect("fixture text")
                            .as_bytes()
                            .to_vec()
                    };
                    fs::write(path, bytes).expect("seed fixture");
                }
            }
        }
        let mut actual = json!({"before":snapshot(root),"runs":[]});
        let mut runs = Vec::new();
        for args in input["runs"].as_array().expect("recorded runs") {
            let args = args
                .as_array()
                .expect("argv array")
                .iter()
                .map(|v| v.as_str().expect("argv string").to_owned())
                .collect::<Vec<_>>();
            let result = tool::native::run_with_date(&args, root, &date);
            let mut output =
                json!({"stdout":result.stdout,"stderr":result.stderr,"status":result.exit_code});
            if let Some(error) = result.error {
                output["error"] = json!(error);
            }
            output["writes"] = json!(result.writes);
            output["files"] = snapshot(root);
            runs.push(output);
        }
        actual["runs"] = json!(runs);
        assert_eq!(
            actual.to_string(),
            case["ok"].to_string(),
            "filesystem scenario {}",
            root.display()
        );
        count += 1;
    }
    assert!(count >= 17);
    eprintln!("{count} native extractor filesystem scenarios match");
}

#[test]
fn public_adapter_uses_real_clock_and_keeps_unchanged_file_mtimes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("test-fixtures/public-tool");
    fs::create_dir_all(&root).expect("owned test root");
    let md = "### 2.1 행정어\n#### 카테고리 1. 행정 관습어\n|😀귀하|고객님|맥락😀|\n";
    fs::write(root.join("principles.md"), md).expect("fixture markdown");
    let (stdout, stderr, code) =
        domain::port::run_tool("extract-jargon", &["--dry-run".to_owned()], &root)
            .expect("dry run");
    assert_eq!(code, 0);
    assert!(stdout.ends_with('\n'));
    assert!(stderr.starts_with("[dry-run] 원본 1개"));
    let dry: Value = serde_json::from_str(&stdout).expect("JSON stdout");
    assert_eq!(dry["entries"][0]["banned"], "😀귀하");
    let (_, _, code) =
        domain::port::run_tool("scripts/extract-jargon.js", &[], &root).expect("write files");
    assert_eq!(code, 0);
    let names = ["jargon-dictionary.json", "jargon-dictionary.js"];
    let before = names.map(|name| {
        fs::metadata(root.join(name))
            .expect("written asset")
            .modified()
            .expect("mtime")
    });
    let bytes = names.map(|name| fs::read(root.join(name)).expect("written bytes"));
    let (stdout, stderr, code) =
        domain::port::run_tool("extract-jargon.js", &["--version".to_owned()], &root)
            .expect("idempotent main");
    assert_eq!(code, 0);
    assert!(stdout.is_empty());
    assert!(stderr.starts_with("ℹ️ jargon-dictionary assets already up to date"));
    for (index, name) in names.iter().enumerate() {
        assert_eq!(
            fs::metadata(root.join(name))
                .expect("unchanged asset")
                .modified()
                .expect("mtime"),
            before[index]
        );
        assert_eq!(
            fs::read(root.join(name)).expect("unchanged bytes"),
            bytes[index]
        );
    }
    fs::remove_dir_all(root).expect("remove owned temporary fixture");
}
