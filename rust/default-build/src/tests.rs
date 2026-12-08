use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

#[test]
fn windows_drive_and_case_insensitive_unc_keep_unpaired_utf16_suffixes() {
    let raw_suffix = [0xd800, 92, 0xdc00, 37, 34];
    let mut drive = "\\\\?\\c:\\".encode_utf16().collect::<Vec<_>>();
    drive.extend(raw_suffix);
    let mut expected = "c:\\".encode_utf16().collect::<Vec<_>>();
    expected.extend(raw_suffix);
    assert_eq!(windows_cli_units(&drive), expected);
    for prefix in ["\\\\?\\UNC\\", "\\\\?\\unc\\", "\\\\?\\UnC\\"] {
        let mut unc = prefix.encode_utf16().collect::<Vec<_>>();
        unc.extend(raw_suffix);
        let mut expected = vec![92, 92];
        expected.extend(raw_suffix);
        assert_eq!(windows_cli_units(&unc), expected);
    }
}

#[test]
fn windows_unsupported_namespaces_and_relative_drive_paths_are_unchanged() {
    for name in [
        "\\\\?\\GLOBALROOT\\Device\\file",
        "\\\\?\\Volume{123}\\file",
        "\\\\?\\pipe\\name",
        "\\\\.\\pipe\\name",
        "\\\\?\\C:relative",
        "C:\\plain",
    ] {
        let mut units = name.encode_utf16().collect::<Vec<_>>();
        units.push(0xd800);
        assert_eq!(windows_cli_units(&units), units);
    }
}

#[test]
fn compiler_commands_preserve_explicit_owned_target_directory() {
    let f = Fixture::new();
    let expected = std::env::var_os("CARGO_TARGET_DIR");
    let command = tools::command(OsStr::new("cargo"), &[], &f.0);
    let selected = command
        .get_envs()
        .find(|(key, _)| *key == OsStr::new("CARGO_TARGET_DIR"))
        .and_then(|(_, value)| value.map(OsStr::to_owned));
    assert_eq!(selected, expected);
}

#[test]
fn configured_outer_builder_installs_locked_sibling_dependencies() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let config = document(&root.join("vercel.json")).unwrap();
    let builds = config["builds"].as_array().unwrap();
    assert_eq!(builds.len(), 1);
    assert_eq!(builds[0]["src"], "rust/default-build/package.json");
    assert_eq!(builds[0]["config"]["zeroConfig"], true);
    assert_eq!(
        builds[0]["config"]["installCommand"],
        "npm ci --prefix ../research/platform-runner --no-audit --no-fund"
    );
    let entry = root.join(builds[0]["src"].as_str().unwrap());
    assert_eq!(
        entry
            .parent()
            .unwrap()
            .join("../research/platform-runner")
            .canonicalize()
            .unwrap(),
        root.join("rust/research/platform-runner")
            .canonicalize()
            .unwrap()
    );
}
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "krds-default-build-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        fs::create_dir_all(path.join("rust/default-build")).unwrap();
        fs::write(path.join("rust/default-build/Cargo.toml"), "").unwrap();
        Self(fs::canonicalize(path).unwrap())
    }
    fn product(&self, run: &Path) -> PathBuf {
        let product = run.join("product");
        fs::create_dir(&product).unwrap();
        let source = run.join("html");
        let pkg = run.join("pkg");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&pkg).unwrap();
        fs::write(source.join("_config.yml"), "exclude: []\n").unwrap();
        fs::write(
            source.join("index.html"),
            "<html><head></head><body>한국어 😀<script>original()</script></body></html>",
        )
        .unwrap();
        fs::write(
            pkg.join("krds_web.js"),
            "export default async function init() {}\n",
        )
        .unwrap();
        fs::write(pkg.join("krds_web_bg.wasm"), b"\0asm\x01\0\0\0").unwrap();
        krds_package::build(&source, &pkg, &product.join("site"), false).unwrap();
        fs::write(
            product.join("release-manifest.json"),
            "{\"schema\":\"krds/native-release@1\"}",
        )
        .unwrap();
        fs::write(product.join(executable("krds-server")), "native fixture").unwrap();
        product
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn absent_product_cannot_start_original_server() {
    let f = Fixture::new();
    fs::write(f.0.join("server.js"), "must not execute").unwrap();
    let args = vec![
        "start".into(),
        "--source".into(),
        f.0.as_os_str().to_owned(),
    ];
    assert!(run(&args).unwrap_err().contains("build:rust"));
    assert_eq!(
        fs::read_to_string(f.0.join("server.js")).unwrap(),
        "must not execute"
    );
    assert!(!f.0.join("rust/build").exists());
}

#[test]
fn unknown_managed_root_is_preserved() {
    let f = Fixture::new();
    let base = f.0.join("rust/build/default-native");
    fs::create_dir_all(&base).unwrap();
    fs::write(base.join("user.txt"), "retain").unwrap();
    assert!(storage::Store::open(&f.0, "native").is_err());
    assert_eq!(fs::read(base.join("user.txt")).unwrap(), b"retain");
    assert!(!base.join("owner.json").exists());
}

#[test]
fn native_promotions_keep_old_product_immutable_and_reject_failed_site() {
    let f = Fixture::new();
    let store = storage::Store::open(&f.0, "native").unwrap();
    let first = f.product(&store.fresh_run().unwrap());
    store.native(&f.0, &first).unwrap();
    let original = storage::tree(&first).unwrap();
    let second = f.product(&store.fresh_run().unwrap());
    fs::write(second.join("site/index.html"), "changed").unwrap();
    assert!(store.native(&f.0, &second).is_err());
    assert_eq!(storage::selected_native(&f.0).unwrap(), first);
    let third = f.product(&store.fresh_run().unwrap());
    store.native(&f.0, &third).unwrap();
    assert_eq!(storage::selected_native(&f.0).unwrap(), third);
    assert_eq!(storage::tree(&first).unwrap(), original);
}

#[test]
fn selected_release_tampering_is_rejected() {
    let f = Fixture::new();
    let store = storage::Store::open(&f.0, "native").unwrap();
    let product = f.product(&store.fresh_run().unwrap());
    store.native(&f.0, &product).unwrap();
    fs::write(product.join(executable("krds-server")), "tampered").unwrap();
    assert!(
        storage::selected_native(&f.0)
            .unwrap_err()
            .contains("changed")
    );
}

#[cfg(unix)]
#[test]
fn selected_release_permission_changes_are_rejected() {
    use std::os::unix::fs::PermissionsExt;
    let f = Fixture::new();
    let store = storage::Store::open(&f.0, "native").unwrap();
    let product = f.product(&store.fresh_run().unwrap());
    store.native(&f.0, &product).unwrap();
    fs::set_permissions(
        product.join(executable("krds-server")),
        fs::Permissions::from_mode(0o700),
    )
    .unwrap();
    assert!(
        storage::selected_native(&f.0)
            .unwrap_err()
            .contains("changed")
    );
}

#[test]
fn publishing_refuses_unknown_output_and_preserves_changed_owned_output() {
    let f = Fixture::new();
    let store = storage::Store::open(&f.0, "cloudflare").unwrap();
    let source = store.fresh_run().unwrap().join("project");
    fs::create_dir(&source).unwrap();
    fs::write(source.join("file"), "new").unwrap();
    let destination = store.base.join("project");
    fs::create_dir(&destination).unwrap();
    fs::write(destination.join("user"), "retain").unwrap();
    assert!(
        store
            .publish(&f.0, &source, &destination, "site".into())
            .is_err()
    );
    assert_eq!(fs::read(destination.join("user")).unwrap(), b"retain");
    fs::remove_dir_all(&destination).unwrap();
    store
        .publish(&f.0, &source, &destination, "site".into())
        .unwrap();
    fs::write(destination.join("user"), "retain again").unwrap();
    assert!(
        store
            .publish(&f.0, &source, &destination, "site".into())
            .is_err()
    );
    assert_eq!(fs::read(destination.join("user")).unwrap(), b"retain again");
}

#[test]
fn published_files_are_independent_from_the_retained_build_run() {
    for platform in ["vercel", "cloudflare"] {
        let f = Fixture::new();
        let store = storage::Store::open(&f.0, platform).unwrap();
        let source = store.fresh_run().unwrap().join("payload");
        fs::create_dir(&source).unwrap();
        let original = source.join("LICENSE");
        fs::write(&original, "retained bytes").unwrap();
        let destination = store.base.join("published");
        store
            .publish(&f.0, &source, &destination, "site".into())
            .unwrap();
        let published = storage::tree(&destination).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            assert_eq!(
                fs::metadata(destination.join("LICENSE")).unwrap().nlink(),
                1
            );
        }
        fs::write(&original, "changed build input").unwrap();
        assert_eq!(storage::tree(&destination).unwrap(), published);
        fs::write(destination.join("LICENSE"), "changed published output").unwrap();
        assert_eq!(fs::read(&original).unwrap(), b"changed build input");
    }
}

#[test]
fn completed_output_promotion_retains_previous_bytes() {
    let f = Fixture::new();
    let store = storage::Store::open(&f.0, "vercel").unwrap();
    let destination = f.0.join("rust/default-build/.vercel/output");
    let first = store.fresh_run().unwrap().join("payload");
    fs::create_dir(&first).unwrap();
    fs::write(first.join("file"), "first").unwrap();
    store
        .publish(&f.0, &first, &destination, "first-site".into())
        .unwrap();
    let second = store.fresh_run().unwrap().join("payload");
    fs::create_dir(&second).unwrap();
    fs::write(second.join("file"), "second").unwrap();
    store
        .publish(&f.0, &second, &destination, "second-site".into())
        .unwrap();
    assert_eq!(fs::read(destination.join("file")).unwrap(), b"second");
    assert_eq!(fs::read(first.join("file")).unwrap(), b"first");
    assert_eq!(
        store.latest().unwrap().unwrap().site_manifest_sha256,
        "second-site"
    );
    assert!(!f.0.join(".vercel").exists());
}

#[test]
fn unknown_unicode_selection_entry_is_rejected_without_panicking() {
    let f = Fixture::new();
    let store = storage::Store::open(&f.0, "native").unwrap();
    let product = f.product(&store.fresh_run().unwrap());
    store.native(&f.0, &product).unwrap();
    fs::write(store.base.join("selections/000000000000000000é.json"), "{}").unwrap();
    assert!(storage::selected_native(&f.0).is_err());
}

#[test]
fn build_arguments_preserve_unicode_paths_and_reject_duplicate_flags() {
    let f = Fixture::new();
    let args = vec![
        "build".into(),
        "vercel".into(),
        "--source".into(),
        f.0.as_os_str().to_owned(),
        "--node".into(),
        OsString::from("node 한국어 path"),
    ];
    assert_eq!(
        options(&args).unwrap().node.unwrap(),
        PathBuf::from("node 한국어 path")
    );
    let mut duplicate = args;
    duplicate.extend(["--source".into(), f.0.as_os_str().to_owned()]);
    assert!(options(&duplicate).is_err());
}

#[test]
fn vercel_validation_rejects_development_and_wrong_runtime_artifacts() {
    let f = Fixture::new();
    let store = storage::Store::open(&f.0, "vercel").unwrap();
    let run = store.fresh_run().unwrap();
    let product = f.product(&run);
    let payload = run.join("output");
    fs::create_dir_all(payload.join("static")).unwrap();
    fs::rename(product.join("site"), payload.join("static/public")).unwrap();
    let function = payload.join("functions/api/generate.func");
    fs::create_dir_all(&function).unwrap();
    let mut elf = vec![0u8; 20];
    elf[..4].copy_from_slice(b"\x7fELF");
    elf[4] = 2;
    elf[5] = 1;
    elf[18] = 62;
    fs::write(function.join("executable"), &elf).unwrap();
    let function_config = json!({"runtime":"executable","handler":"executable","runtimeLanguage":"rust","architecture":"x86_64","supportsResponseStreaming":true});
    fs::write(
        function.join(".vc-config.json"),
        serde_json::to_vec(&function_config).unwrap(),
    )
    .unwrap();
    let headers = krds_platform_assembly::SECURITY_HEADERS
        .into_iter()
        .map(|(name, value)| (name.to_owned(), json!(value)))
        .collect::<serde_json::Map<_, _>>();
    fs::write(payload.join("config.json"), serde_json::to_vec(&json!({"version":3,"routes":[{"headers":headers},{"dest":"/api/generate"}],"overrides":{"public/wasm/krds_web_bg.wasm":{"contentType":"application/wasm"}}})).unwrap()).unwrap();
    let info = run.join("build-info.json");
    fs::write(
        &info,
        serde_json::to_vec(&json!({"deployable":true,"sha256":hash(&elf)})).unwrap(),
    )
    .unwrap();
    verify_vercel(&payload, &run).unwrap();
    fs::write(
        &info,
        serde_json::to_vec(&json!({"deployable":false,"sha256":hash(&elf)})).unwrap(),
    )
    .unwrap();
    assert!(verify_vercel(&payload, &run).is_err());
    fs::write(
        &info,
        serde_json::to_vec(&json!({"deployable":true,"sha256":hash(&elf)})).unwrap(),
    )
    .unwrap();
    fs::write(
        function.join(".vc-config.json"),
        "{\"runtime\":\"nodejs22.x\"}",
    )
    .unwrap();
    assert!(verify_vercel(&payload, &run).is_err());
}
