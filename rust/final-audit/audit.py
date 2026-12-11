#!/usr/bin/env python3
"""Read-only migration audit with content-addressed copies of consumed text.

All writes are restricted to this report's evidence directory. This tool does
not rebuild products, run servers, alter recordings, or modify source inputs.
"""
from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[2]
OUT = Path(__file__).resolve().parent
BASE = "ba286e065f7cb1f27019db3e1518466ac60fe2b0"
EXCLUDED = {".git", "node_modules", "target", "final-audit", "browser-state"}


def now():
    return dt.datetime.now(dt.timezone.utc).isoformat()


def save(name, value):
    dest = (OUT / name).resolve()
    if not dest.is_relative_to(OUT):
        raise ValueError("Output outside owned audit directory")
    dest.parent.mkdir(parents=True, exist_ok=True)
    dest.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n")


def consume(path, role="read", snapshot=True):
    source = Path(path)
    if not source.is_absolute():
        source = ROOT / source
    raw = source.read_bytes()
    digest = hashlib.sha256(raw).hexdigest()
    try:
        label = str(source.relative_to(ROOT))
    except ValueError:
        label = str(source)
    entry = {"path": label, "sha256": digest, "bytes": len(raw), "consumed_at": now(), "role": role}
    if snapshot and len(raw) < 10_000_000 and b"\x00" not in raw[:4096]:
        copy = OUT / "inputs" / digest
        copy.parent.mkdir(parents=True, exist_ok=True)
        if not copy.exists():
            copy.write_bytes(raw)
        entry["snapshot"] = str(copy.relative_to(ROOT))
    with (OUT / "consumed-inputs.jsonl").open("a") as f:
        f.write(json.dumps(entry, ensure_ascii=False) + "\n")
    return raw, entry


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT)


def candidates():
    for current, dirs, files in os.walk(ROOT):
        dirs[:] = sorted(d for d in dirs if d not in EXCLUDED and not d.startswith(".gstack"))
        if Path(current).relative_to(ROOT).parts[:1] == ("graft",):
            dirs[:] = []
            continue
        for name in sorted(files):
            path = Path(current) / name
            if not path.is_symlink():
                yield path


def integrity():
    records, changes = [], []
    paths = git("ls-tree", "-r", "--name-only", "-z", BASE).split(b"\0")
    for encoded in paths:
        if not encoded:
            continue
        name = encoded.decode()
        original = git("show", f"{BASE}:{name}")
        old_sha = hashlib.sha256(original).hexdigest()
        p = ROOT / name
        current, current_entry = consume(p, "base-source-integrity", snapshot=False) if p.is_file() else (None, {})
        row = {"path": name, "base_sha256": old_sha, "working_sha256": current_entry.get("sha256"), "equal": current == original}
        records.append(row)
        if not row["equal"]:
            changes.append(row)
    value = {"checked_at": now(), "base": BASE, "head": git("rev-parse", "HEAD").decode().strip(), "branch": git("branch", "--show-current").decode().strip(), "base_files": len(records), "changed": changes, "files": records}
    save("base-integrity.json", value)
    print(json.dumps({k:v for k,v in value.items() if k != "files"}, ensure_ascii=False, indent=2))


def summary():
    manifest = OUT / "consumed-inputs.jsonl"
    rows = [json.loads(x) for x in manifest.read_text().splitlines()] if manifest.exists() else []
    by_path = {}
    for row in rows:
        versions = by_path.setdefault(row["path"], {})
        previous = versions.get(row["sha256"])
        entry = dict(row)
        entry["roles"] = sorted(set((previous or {}).get("roles", []) + [row["role"]]))
        entry["observations"] = (previous or {}).get("observations", 0) + 1
        entry["first_consumed_at"] = (previous or {}).get("first_consumed_at", row["consumed_at"])
        entry["last_consumed_at"] = row["consumed_at"]
        if previous and previous.get("snapshot") and not entry.get("snapshot"):
            entry["snapshot"] = previous["snapshot"]
        versions[row["sha256"]] = entry
    result = {"generated_at": now(), "inputs": [{"path": p, "versions": list(v.values())} for p,v in sorted(by_path.items())]}
    save("consumed-inputs.json", result)
    print(json.dumps({"paths": len(by_path), "versions": sum(len(v) for v in by_path.values()), "changed_during_review": [p for p,v in by_path.items() if len(v)>1]}, ensure_ascii=False, indent=2))


def main():
    parser = argparse.ArgumentParser()
    sub = parser.add_subparsers(dest="command", required=True)
    read = sub.add_parser("read")
    read.add_argument("paths", nargs="+")
    read.add_argument("--start", type=int, default=1)
    read.add_argument("--end", type=int)
    read.add_argument("--role", default="read")
    sub.add_parser("integrity")
    sub.add_parser("summary")
    digest = sub.add_parser("hash")
    digest.add_argument("paths", nargs="+")
    digest.add_argument("--role", default="artifact-hash")
    search = sub.add_parser("search")
    search.add_argument("pattern")
    search.add_argument("--prefix", default="")
    search.add_argument("--suffix", nargs="*", default=[".rs", ".js", ".mjs", ".html", ".py", ".sh", ".yml", ".toml", ".json"])
    search.add_argument("--output", default="search.json")
    args = parser.parse_args()
    if args.command == "integrity":
        integrity()
    elif args.command == "summary":
        summary()
    elif args.command == "hash":
        for p in args.paths:
            _, row = consume(p, args.role, snapshot=False)
            print(json.dumps(row, ensure_ascii=False))
    elif args.command == "read":
        for p in args.paths:
            raw, row = consume(p, args.role)
            print(f"\n{row['path']} sha256={row['sha256']} ({row['bytes']} bytes)")
            lines = raw.decode(errors="replace").splitlines()
            end = args.end or len(lines)
            for line_no in range(args.start, min(end, len(lines)) + 1):
                print(f"{line_no:5}: {lines[line_no-1]}")
    elif args.command == "search":
        pattern = re.compile(args.pattern)
        hits = []
        for p in candidates():
            name = str(p.relative_to(ROOT))
            if not name.startswith(args.prefix) or p.suffix not in args.suffix:
                continue
            raw, entry = consume(p, "literal-audit:" + args.pattern, snapshot=False)
            for i,line in enumerate(raw.decode(errors="replace").splitlines(), 1):
                if pattern.search(line):
                    hits.append({"path": name, "line": i, "text": line, "sha256": entry["sha256"]})
        save(args.output, {"pattern": args.pattern, "prefix": args.prefix, "checked_at": now(), "hits": hits})
        for hit in hits:
            print(f"{hit['path']}:{hit['line']}: {hit['text']}")


if __name__ == "__main__":
    main()
