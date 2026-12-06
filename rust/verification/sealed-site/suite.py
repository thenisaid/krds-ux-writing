"""Sequential checks share one dedicated Cargo target; no fixture replay writes."""
import pathlib
import subprocess
import sys

root = pathlib.Path(__file__).resolve().parents[3]
runner = pathlib.Path(__file__).with_name("check.py")
cargo = ["cargo", "+1.99.1"]
checks = []
for name, manifest in [
    ("package", "rust/package/Cargo.toml"),
    ("host", "rust/http-host/Cargo.toml"),
    ("app", "rust/app/Cargo.toml"),
    ("platform", "rust/research/platform-runner/Cargo.toml"),
]:
    checks.append((name + "-fmt", cargo + ["fmt", "--check", "--manifest-path", manifest]))
    if name != "package":
        checks.append((name + "-clippy", cargo + ["clippy", "--offline", "--locked", "--all-targets", "--manifest-path", manifest, "--", "-D", "warnings"]))
checks += [
    ("platform-tests", cargo + ["test", "--offline", "--locked", "--manifest-path", "rust/research/platform-runner/Cargo.toml"]),
    ("vercel-clippy", cargo + ["clippy", "--offline", "--locked", "--all-targets", "--manifest-path", "rust/vercel/Cargo.toml", "--", "-D", "warnings"]),
    ("probe-build", cargo + ["build", "--offline", "--locked", "--manifest-path", "rust/verification/sealed-site/probe/Cargo.toml"]),
    ("asset-probe", [str(root / "rust/build/app-lift-target/debug/krds-sealed-site-probe"), str(root), str(root / "rust/dist/final-coercion-internal/site")]),
    ("app-build", cargo + ["build", "--offline", "--locked", "--release", "--manifest-path", "rust/app/Cargo.toml"]),
    ("app-replay", ["/opt/homebrew/bin/rust-anything", "app", "replay", str(root), "--build", "/usr/bin/env PATH= RUST_ANYTHING_UNIT_SERVER=original " + str(root / "rust/build/app-lift-target/release/krds-server"), "--json"]),
    ("platform-vercel-source", cargo + ["run", "--offline", "--locked", "--manifest-path", "rust/research/platform-runner/Cargo.toml", "--", "vercel", "--root", str(root), "--site", str(root / "rust/dist/final-coercion-internal/site"), "--out", str(root / "rust/verification/sealed-site/target/vercel-source")]),
    ("platform-vercel-build", cargo + ["check", "--offline", "--locked", "--all-targets", "--manifest-path", "rust/verification/sealed-site/target/vercel-source/Cargo.toml"]),
    ("platform-cloudflare-source", cargo + ["run", "--offline", "--locked", "--manifest-path", "rust/research/platform-runner/Cargo.toml", "--", "cloudflare", "--root", str(root), "--site", str(root / "rust/dist/final-coercion-internal/site"), "--out", str(root / "rust/verification/sealed-site/target/cloudflare-source")]),
]
for label, command in checks:
    result = subprocess.run([sys.executable, str(runner), label, "--", *command], cwd=root)
    if result.returncode:
        raise SystemExit(result.returncode)
