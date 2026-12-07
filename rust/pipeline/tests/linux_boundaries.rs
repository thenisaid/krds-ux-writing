use krds_pipeline::{CONTAINER_IMAGE, bytes, files, products, runner::Runner};
use serde_json::{Value, json};
use std::fs;

// Byte-identical retained output from run 47722925969; it is never replayed.
const ORIGINALS: &[u8] = include_bytes!("fixtures/hosted-linux-operations-cases.asset");
const COMPARISONS: &[u8] = include_bytes!("fixtures/hosted-linux-operations-report.asset");
const BINARY_SHA256: &str = "0f5ae4da05921b4795d313f4bc1cb2ded5e99ec865fe6d20c65b94dc78262692";

#[test]
fn retained_linux_report_accepts_all_36_exact_rows_without_a_differences_field() {
    assert_eq!(
        files::hash(ORIGINALS),
        "4a0e3ffb7ffec9af12d347d4d77139bb7a7dc3dd59e4b203b68f84aeb3d71388"
    );
    assert_eq!(
        files::hash(COMPARISONS),
        "c988ab7f76d2ef8127b02c2201237cae7c683920a8a9f555c683eeb7aa1958cc"
    );
    let report: Value = serde_json::from_slice(COMPARISONS).unwrap();
    assert!(report.get("differences").is_none());
    bytes::validate_operations_report(&report, ORIGINALS, 36, BINARY_SHA256).unwrap();
    let mut rejected = Vec::new();
    for (field, value) in [
        ("platform", json!("macos")),
        ("total", json!(35)),
        ("passed", json!(true)),
        ("passed", json!(35)),
        ("records_sha256", json!("0".repeat(64))),
        ("binary_sha256", json!("0".repeat(64))),
        ("differences", json!(["concealed mismatch"])),
    ] {
        let mut changed = report.clone();
        changed[field] = value;
        rejected.push(changed);
    }
    let mut missing = report.clone();
    missing["rows"].as_array_mut().unwrap().pop();
    rejected.push(missing);
    let mut swapped = report.clone();
    swapped["rows"].as_array_mut().unwrap().swap(0, 1);
    rejected.push(swapped);
    let mut duplicate = report.clone();
    duplicate["rows"][1] = duplicate["rows"][0].clone();
    rejected.push(duplicate);
    for (field, value) in [
        ("passed", json!(false)),
        ("label", json!("different-input")),
        (
            "actual",
            json!({"code": 0, "stdout":"", "stderr":"", "files":{}}),
        ),
        (
            "expected",
            json!({"code": 0, "stdout":"", "stderr":"", "files":{}}),
        ),
    ] {
        let mut changed = report.clone();
        changed["rows"][0][field] = value;
        rejected.push(changed);
    }
    for changed in rejected {
        assert!(bytes::validate_operations_report(&changed, ORIGINALS, 36, BINARY_SHA256).is_err());
    }
    assert!(bytes::validate_operations_report(&report, ORIGINALS, 2, BINARY_SHA256).is_err());
    let mut altered_records = ORIGINALS.to_vec();
    altered_records.push(b' ');
    assert!(
        bytes::validate_operations_report(&report, &altered_records, 36, BINARY_SHA256).is_err()
    );
}

#[test]
fn two_input_contract_cannot_be_satisfied_by_summary_flags_or_missing_byte_results() {
    // Private contract model only; it is not a new command-error oracle.
    let originals: Value = serde_json::from_slice(ORIGINALS).unwrap();
    let report: Value = serde_json::from_slice(COMPARISONS).unwrap();
    let mut original =
        json!({"platform":"linux","rows":originals["rows"].as_array().unwrap()[..2]});
    let mut report = json!({"platform":"linux", "binary_sha256":BINARY_SHA256,
        "total":2,"passed":2,"rows":report["rows"].as_array().unwrap()[..2]});
    let records = serde_json::to_vec(&original).unwrap();
    report["records_sha256"] = json!(files::hash(&records));
    bytes::validate_operations_report(&report, &records, 2, BINARY_SHA256).unwrap();
    for count in [0, 1, 3, 27, 36, 38, 76] {
        assert!(
            bytes::validate_operations_report(&report, &records, count, BINARY_SHA256).is_err()
        );
    }
    original["rows"][0]["expected"]
        .as_object_mut()
        .unwrap()
        .remove("files");
    report["rows"][0]["expected"] = original["rows"][0]["expected"].clone();
    report["rows"][0]["actual"] = original["rows"][0]["expected"].clone();
    let records = serde_json::to_vec(&original).unwrap();
    report["records_sha256"] = json!(files::hash(&records));
    assert!(bytes::validate_operations_report(&report, &records, 2, BINARY_SHA256).is_err());
}

#[test]
fn container_identity_requires_an_explicit_nonroot_uid_and_gid() {
    for (uid, gid) in [(0, 0), (0, 1001), (1001, 0)] {
        assert!(products::container_user(uid, gid).is_err());
    }
    assert_eq!(products::container_user(1001, 128).unwrap(), "1001:128");
    let tmp = tempfile::tempdir().unwrap();
    let marker = tmp.path().join("ordinary-file");
    files::create(&marker, b"untouched marker\n").unwrap();
    assert!(products::container_identity(&marker).is_err());
    assert_eq!(files::read(&marker).unwrap(), b"untouched marker\n");
}

fn flag<'a>(args: &'a [String], name: &str) -> &'a str {
    &args[args.iter().position(|arg| arg == name).unwrap() + 1]
}

#[test]
fn actual_scratch_selection_is_writable_by_its_selected_user_and_keeps_all_input_mounts_readonly() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let release = root.join("release");
    let fixtures = root.join("fixtures");
    let cli = root.join("cli");
    let executable = root.join("pipeline");
    let output = root.join("reports");
    for directory in [
        release.join("public"),
        release.join("internal"),
        release.join("anchors"),
        fixtures.clone(),
        cli.clone(),
        output.clone(),
    ] {
        fs::create_dir_all(directory).unwrap();
    }
    for path in [
        executable.clone(),
        release.join("public/marker"),
        release.join("internal/marker"),
        release.join("anchors/marker"),
        fixtures.join("marker"),
        cli.join("marker"),
    ] {
        files::create(&path, b"unchanged read-only mount input\n").unwrap();
    }
    let before = [
        files::tree(&release).unwrap(),
        files::tree(&fixtures).unwrap(),
        files::tree(&cli).unwrap(),
    ];
    if !cfg!(unix) {
        assert!(
            products::container_arguments(
                &release,
                &fixtures,
                &cli,
                &executable,
                &output,
                "public"
            )
            .unwrap_err()
            .contains("requires Unix")
        );
        assert!(!output.join("public").exists());
        return;
    }
    for name in ["public", "internal"] {
        let (args, identity) =
            products::container_arguments(&release, &fixtures, &cli, &executable, &output, name)
                .unwrap();
        assert_eq!(identity["mode"], 0o700);
        assert_eq!(identity["nonroot"], true);
        assert_eq!(flag(&args, "--user"), identity["user"].as_str().unwrap());
        assert_ne!(identity["uid"], 0);
        assert_ne!(identity["gid"], 0);
        assert_eq!(flag(&args, "--network"), "none");
        assert_eq!(flag(&args, "--cap-drop"), "ALL");
        assert_eq!(flag(&args, "--security-opt"), "no-new-privileges");
        assert_eq!(flag(&args, "--pids-limit"), "256");
        assert_eq!(flag(&args, "--tmpfs"), "/tmp:rw,noexec,nosuid,size=128m");
        assert!(args.iter().any(|arg| arg == "--read-only"));
        assert!(args.iter().any(|arg| arg == CONTAINER_IMAGE));
        let mounts: Vec<_> = args
            .windows(2)
            .filter(|pair| pair[0] == "--mount")
            .map(|pair| &pair[1])
            .collect();
        assert_eq!(mounts.len(), 6);
        assert_eq!(
            mounts
                .iter()
                .filter(|mount| mount.ends_with(",readonly"))
                .count(),
            5
        );
        let writable = mounts
            .iter()
            .find(|mount| !mount.ends_with(",readonly"))
            .unwrap();
        assert_eq!(
            **writable,
            format!(
                "type=bind,source={},target=/reports",
                files::p(&fs::canonicalize(output.join(name)).unwrap()).unwrap()
            )
        );
        let qualification = output.join(name).join("qualification");
        let runner = Runner::new(&qualification, None).unwrap();
        assert_eq!(
            products::container_identity(&runner.out).unwrap()["user"],
            identity["user"]
        );
        files::create(&runner.out.join("marker"), b"retained scratch evidence\n").unwrap();
        assert!(Runner::new(&qualification, None).is_err());
        assert!(
            products::container_arguments(&release, &fixtures, &cli, &executable, &output, name)
                .is_err()
        );
        assert_eq!(
            files::read(&runner.out.join("marker")).unwrap(),
            b"retained scratch evidence\n"
        );
    }
    assert_eq!(
        before,
        [
            files::tree(&release).unwrap(),
            files::tree(&fixtures).unwrap(),
            files::tree(&cli).unwrap()
        ]
    );
    assert!(
        products::container_arguments(
            &release,
            &fixtures,
            &cli,
            &executable,
            &output,
            "../outside"
        )
        .is_err()
    );
    assert!(!root.join("outside").exists());
    #[cfg(unix)]
    {
        let alias = root.join("output-alias");
        std::os::unix::fs::symlink(&output, &alias).unwrap();
        assert!(
            products::container_arguments(&release, &fixtures, &cli, &executable, &alias, "public")
                .unwrap_err()
                .contains("ordinary directory")
        );
        assert_eq!(files::tree(&fixtures).unwrap(), before[1]);
    }
}
