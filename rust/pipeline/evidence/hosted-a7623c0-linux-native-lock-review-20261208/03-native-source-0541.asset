use krds_web_product::core as js;
use serde_json::{Value, json};
use std::collections::BTreeSet;

pub fn js_sort(paths: &mut [String]) {
    paths.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
}
pub fn matches_forbidden<'a>(path: &str, prefixes: &'a [String]) -> Option<&'a str> {
    #[cfg(target_os = "windows")]
    let path = path.replace('\\', "/");
    prefixes
        .iter()
        .find(|prefix| {
            path == prefix.strip_suffix('/').unwrap_or(prefix) || path.starts_with(prefix.as_str())
        })
        .filter(|prefix| !prefix.is_empty())
        .map(String::as_str)
}
pub fn matches_allowlist(path: &str, files: &[String]) -> bool {
    matches!(
        path,
        "package.json" | "README.md" | "LICENSE" | "LICENSE.txt" | "LICENCE"
    ) || files.iter().any(|entry| {
        if let Some(dir) = entry.strip_suffix('/') {
            path == dir || path.starts_with(entry)
        } else {
            path == entry
        }
    })
}
pub fn classify(actual: &[String], release: &[String], repo: &[String]) -> Vec<String> {
    let mut violations = Vec::new();
    let overlap: Vec<_> = release
        .iter()
        .filter(|p| repo.contains(p))
        .cloned()
        .collect();
    if !overlap.is_empty() {
        violations.push(format!(
            "배포 산출물 분류: releaseFiles와 repoOnlyFiles에 동시에 선언된 파일 — {}",
            overlap.join(", ")
        ));
    }
    let declared: BTreeSet<_> = release.iter().chain(repo).collect();
    let actual_set: BTreeSet<_> = actual.iter().collect();
    for path in actual {
        if !declared.contains(path) {
            violations.push(format!("배포 산출물 분류: release-manifest.json의 releaseFiles/repoOnlyFiles 어디에도 선언되지 않은 파일이 offline-app/에 존재함 — \"{path}\" (배포 대상이면 releaseFiles에, 저장소 전용이면 repoOnlyFiles에 추가할 것)"));
        }
    }
    for (label, list) in [("releaseFiles", release), ("repoOnlyFiles", repo)] {
        for path in list {
            if !actual_set.contains(path) {
                violations.push(format!(
                    "배포 산출물 분류: {label}에 선언된 파일이 실제로 없음 — \"{path}\""
                ));
            }
        }
    }
    violations
}
pub fn manifest_paths(markdown: &str) -> Vec<String> {
    let Some(start) = markdown.find("## 파일 목록") else {
        return Vec::new();
    };
    let rest = &markdown[start..];
    let section = rest
        .get(1..)
        .and_then(|s| s.find("\n## "))
        .map_or(rest, |end| &rest[..end + 1]);
    section
        .split('\n')
        .filter_map(|line| {
            if !js::trim(line).starts_with('|') {
                return None;
            }
            let rest = line
                .strip_prefix('|')?
                .trim_start_matches(js::js_space)
                .strip_prefix('\u{0060}')?;
            let end = rest.find('\u{0060}')?;
            if end == 0
                || !rest[end + 1..]
                    .trim_start_matches(js::js_space)
                    .starts_with('|')
            {
                return None;
            }
            Some(rest[..end].to_owned())
        })
        .collect()
}
pub fn drift(actual: &[String], documented: &[String]) -> Vec<String> {
    let files: BTreeSet<_> = documented.iter().filter(|p| !p.ends_with('/')).collect();
    let dirs: Vec<_> = documented
        .iter()
        .filter_map(|p| p.strip_suffix('/'))
        .collect();
    let actual_set: BTreeSet<_> = actual.iter().collect();
    let mut violations = Vec::new();
    for path in actual {
        let in_dir = dirs
            .iter()
            .any(|dir| path == dir || path.starts_with(&format!("{dir}/")));
        if !files.contains(path) && !in_dir {
            violations.push(format!("MANIFEST.md 드리프트: 실제 파일이 MANIFEST.md \"파일 목록\" 표에 문서화되어 있지 않음 — \"{path}\""));
        }
    }
    // JavaScript Set iterates in first occurrence order, not alphabetical order.
    let mut seen = BTreeSet::new();
    for path in documented.iter().filter(|p| !p.ends_with('/')) {
        if seen.insert(path) && !actual_set.contains(path) {
            violations.push(format!("MANIFEST.md 드리프트: 문서화된 파일이 실제로 존재하지 않음 — \"{path}\" (파일이 삭제됐으면 MANIFEST.md도 갱신할 것)"));
        }
    }
    violations
}
pub fn npm_violations(packed: &[String], files: &[String], forbidden: &[String]) -> Vec<String> {
    let mut violations = Vec::new();
    let packed_set: BTreeSet<_> = packed.iter().collect();
    for path in packed {
        if let Some(prefix) = matches_forbidden(path, forbidden) {
            violations.push(format!(
                "npm 번들: forbidden 경로가 npm pack 결과에 포함됨 — \"{path}\" (규칙: {prefix})"
            ));
        }
        if !matches_allowlist(path, files) {
            violations.push(format!("npm 번들: package.json files에 선언되지 않은 파일이 npm pack 결과에 포함됨 — \"{path}\""));
        }
    }
    for entry in files {
        if entry.ends_with('/') {
            if !packed.iter().any(|p| p.starts_with(entry)) {
                violations.push(format!("npm 번들: package.json files에 선언된 디렉터리가 npm pack 결과에 하나도 없음 — \"{entry}\""));
            }
        } else if !packed_set.contains(entry) {
            violations.push(format!("npm 번들: package.json files에 선언된 파일이 npm pack 결과에서 누락됨 — \"{entry}\""));
        }
    }
    violations
}
pub fn bundle_violations(
    actual: &[String],
    declared: &[String],
    label: &str,
    forbidden: &[String],
) -> Vec<String> {
    let mut violations = Vec::new();
    let actual_set: BTreeSet<_> = actual.iter().collect();
    let declared_set: BTreeSet<_> = declared.iter().collect();
    for path in actual {
        let full = format!("{label}/{path}");
        if let Some(prefix) = matches_forbidden(path, forbidden) {
            violations.push(format!(
                "offline-app 번들: forbidden 경로 매치 — \"{full}\" (규칙: {prefix})"
            ));
        }
        if !declared_set.contains(path) {
            violations.push(format!("offline-app 번들: release-manifest.json에 선언되지 않은 파일이 존재함 — \"{full}\" (release-manifest.json의 bundles.offlineApp에서 배포 대상이면 releaseFiles에, 저장소 전용이면 repoOnlyFiles에 추가할 것)"));
        }
    }
    for path in declared {
        if !actual_set.contains(path) {
            violations.push(format!("offline-app 번들: release-manifest.json에 선언되어 있으나 실제 파일이 없음 — \"{label}/{path}\""));
        }
    }
    violations
}
pub fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .map_or(&[][..], Vec::as_slice)
        .iter()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect()
}
pub fn verify_offline(opts: &Value) -> Value {
    let mut actual = strings(&opts["actualPaths"]);
    js_sort(&mut actual);
    let release = strings(&opts["releaseFiles"]);
    let repo = strings(&opts["repoOnlyFiles"]);
    let mut violations = classify(&actual, &release, &repo);
    violations.extend(drift(
        &actual,
        &manifest_paths(js::text(opts, "manifestMarkdown")),
    ));
    let mut ok = Vec::new();
    if violations.is_empty() {
        ok.push(format!(
            "배포 산출물 분류: {}개 배포 대상 + {}개 저장소 전용 파일, 실제 내용과 정확히 일치.",
            release.len(),
            repo.len()
        ));
        ok.push(format!("MANIFEST.md 드리프트: 실제 {}개 파일 모두 문서화되어 있고, 문서화된 항목 모두 실제로 존재함.", actual.len()));
    }
    json!({"okLines":ok,"violations":violations,"actualPaths":actual})
}
pub fn normalize_path(path: &str) -> String {
    let absolute = path.starts_with('/');
    let mut pieces = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if pieces.last().is_some_and(|p| *p != "..") {
                    pieces.pop();
                } else if !absolute {
                    pieces.push(part);
                }
            }
            _ => pieces.push(part),
        }
    }
    let result = format!("{}{}", if absolute { "/" } else { "" }, pieces.join("/"));
    if result.is_empty() {
        ".".into()
    } else {
        result
    }
}
pub fn path_join(root: &str, path: &str) -> String {
    normalize_path(&format!("{root}/{path}"))
}
pub fn verify_release(opts: &Value) -> Value {
    let manifest = &opts["manifest"];
    let pkg = &opts["pkg"];
    let forbidden = strings(&manifest["forbidden"]["prefixes"]);
    let files = strings(&pkg["files"]);
    let mut ok = Vec::new();
    let mut violations = Vec::new();
    if files.is_empty() {
        violations.push("npm 번들: package.json에 \"files\" 필드가 없거나 비어 있다 — allowlist가 존재하지 않으면 저장소 전체가 npm pack 대상이 된다.".to_owned());
    } else if !js::text(opts, "packError").is_empty() {
        violations.push(format!("npm 번들: {}", js::text(opts, "packError")));
    } else {
        let packed = strings(&opts["packedPaths"]);
        let npm = npm_violations(&packed, &files, &forbidden);
        if npm.is_empty() {
            ok.push(format!(
                "npm 번들: {}개 파일 모두 allowlist와 일치, forbidden 경로 없음.",
                packed.len()
            ));
        } else {
            violations.extend(npm);
        }
    }
    let bundle = &manifest["bundles"]["offlineApp"];
    if !js::truthy(bundle) {
        violations.push(
            "offline-app 번들: release-manifest.json에 bundles.offlineApp 정의가 없다.".to_owned(),
        );
    } else if opts["exists"] == false {
        violations.push(format!(
            "offline-app 번들: 디렉터리가 존재하지 않음 — {}",
            path_join(js::text(opts, "rootDir"), js::text(bundle, "root"))
        ));
    } else {
        let mut actual = strings(&opts["actualPaths"]);
        js_sort(&mut actual);
        let mut declared = strings(&bundle["releaseFiles"]);
        declared.extend(strings(&bundle["repoOnlyFiles"]));
        js_sort(&mut declared);
        let issues = bundle_violations(&actual, &declared, js::text(bundle, "root"), &forbidden);
        if issues.is_empty() {
            ok.push(format!("offline-app 번들: {}개 파일 모두 release-manifest.json과 정확히 일치, forbidden 경로 없음.",actual.len()));
        } else {
            violations.extend(issues);
        }
    }
    json!({"okLines":ok,"violations":violations})
}
pub fn copy_plan(opts: &Value) -> Value {
    let root = opts["root"]
        .as_str()
        .filter(|s| !s.is_empty())
        .unwrap_or("/fixture");
    let root = path_join(&path_join(root, "scripts"), "..");
    let dist = path_join(&root, "offline-app/dist");
    let missing = strings(&opts["missing"]);
    let mut operations = vec![json!({"op":"mkdir","path":dist,"recursive":true})];
    let mut stdout = String::new();
    let mut error = None;
    for name in [
        "krds-lint.js",
        "jargon-dictionary.js",
        "rulepack-schema.js",
        "rulepack-validator.js",
    ] {
        let src = path_join(&root, name);
        let dest = path_join(&dist, name);
        if missing.iter().any(|p| p == name) {
            error = Some(format!(
                "Error: ENOENT: no such file or directory, copyfile '{src}' -> '{dest}'"
            ));
            break;
        }
        operations.push(json!({"op":"copy","src":src,"dest":dest}));
        stdout.push_str(&format!("copied {name} -> offline-app/dist/{name}\n"));
    }
    json!({"operations":operations,"stdout":stdout,"error":error})
}
pub fn characterize(unit: &str, input: &str) -> Result<String, String> {
    let value: Value = serde_json::from_str(input).map_err(|e| format!("SyntaxError: {e}"))?;
    let args = &value["args"];
    let output = match (unit, js::text(&value, "fn")) {
        ("build", _) => copy_plan(&value),
        ("offline", "computeBundleClassificationViolations") => json!(classify(
            &strings(&args[0]),
            &strings(&args[1]),
            &strings(&args[2])
        )),
        ("offline", "computeManifestDriftViolations") => {
            json!(drift(&strings(&args[0]), &strings(&args[1])))
        }
        ("offline", "parseManifestTable") => json!(manifest_paths(args[0].as_str().unwrap_or(""))),
        ("offline", "verify") => verify_offline(&args[0]),
        ("release", "matchesForbidden") => json!(matches_forbidden(
            args[0].as_str().unwrap_or(""),
            &strings(&args[1])
        )),
        ("release", "matchesNpmAllowlist") => json!(matches_allowlist(
            args[0].as_str().unwrap_or(""),
            &strings(&args[1])
        )),
        ("release", "computeNpmViolations") => json!(npm_violations(
            &strings(&args[0]),
            &strings(&args[1]),
            &strings(&args[2])
        )),
        ("release", "computeBundleViolations") => json!(bundle_violations(
            &strings(&args[0]),
            &strings(&args[1]),
            args[2].as_str().unwrap_or(""),
            &strings(&args[3])
        )),
        ("release", "verify") => verify_release(&args[0]),
        _ => return Err("TypeError: original[a.fn] is not a function".into()),
    };
    serde_json::to_string(&output).map_err(|e| e.to_string())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn utf16_sort_and_set_order_match_javascript() {
        let mut paths = vec!["\u{ffff}".into(), "😀".into(), "가".into()];
        js_sort(&mut paths);
        assert_eq!(paths, ["가", "😀", "\u{ffff}"]);
        let issues = drift(&[], &["z".into(), "a".into(), "z".into()]);
        assert!(issues[0].contains("\"z\""));
        assert_eq!(issues.len(), 2);
    }
    #[test]
    fn classification_does_not_hide_unknown_directories_or_duplicates() {
        assert_eq!(classify(&["node_modules/a".into()], &[], &[]).len(), 1);
        assert_eq!(classify(&[], &["a".into(), "a".into()], &[]).len(), 2);
        assert_eq!(matches_forbidden("a\\b", &["a/".into()]), None);
        assert!(!matches_allowlist("LICENSE.md", &[]));
    }
    #[test]
    fn table_regex_keeps_anchoring_and_korean_whitespace() {
        let content = "## 파일 목록\n  | \u{0060}skip\u{0060} | x |\n|\u{3000}\u{0060}한글😀/\u{0060}\u{a0}| x |\n## 다음\n| \u{0060}skip\u{0060} |";
        assert_eq!(manifest_paths(content), ["한글😀/"]);
    }
}
