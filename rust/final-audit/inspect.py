#!/usr/bin/env python3
"""Inventory and provenance checks; outputs only in the owned audit directory."""
from __future__ import annotations
import argparse
import collections
import hashlib
from html.parser import HTMLParser
import json
from pathlib import Path
import re
import sys
sys.dont_write_bytecode = True
from audit import BASE, OUT, ROOT, consume, git, now, save


class Scripts(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=False)
        self.scripts, self.handlers, self.current = [], [], None
    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        line = self.getpos()[0]
        for name, value in attrs.items():
            if name.lower().startswith("on"):
                self.handlers.append({"line": line, "tag": tag, "attribute": name, "value": value})
        if tag == "script":
            self.current = {"line": line, "src": attrs.get("src"), "type": attrs.get("type", ""), "text": ""}
            self.scripts.append(self.current)
    def handle_endtag(self, tag):
        if tag == "script":
            self.current = None
    def handle_data(self, data):
        if self.current is not None:
            self.current["text"] += data


def inventory():
    names = [p.decode() for p in git("ls-tree", "-r", "--name-only", "-z", BASE).split(b"\0") if p]
    programs, pages, workflows = [], [], []
    for name in names:
        p = Path(name)
        if name.startswith(("tests/", "local-skills/", ".claude/")):
            continue
        if p.suffix in {".js", ".py", ".sh"} or name == "bin/krds-lint":
            raw, entry = consume(name, "original-entrypoint-inventory")
            programs.append({**entry, "lines": len(raw.splitlines()), "reference_only_after_cutover": True})
        elif p.suffix == ".html":
            raw, entry = consume(name, "original-inline-inventory")
            parser = Scripts()
            parser.feed(raw.decode())
            for script in parser.scripts:
                text = script.pop("text")
                script["inline_lines"] = len(text.strip().splitlines())
                script["body_sha256"] = hashlib.sha256(text.encode()).hexdigest()
                script["executable"] = script["type"].strip().lower() not in {"application/json", "application/ld+json"}
            pages.append({**entry, "scripts": parser.scripts, "inline_handlers": parser.handlers})
        elif name.startswith(".github/workflows/"):
            raw, entry = consume(name, "original-workflow-inventory")
            operations = [{"line": i, "text": line} for i,line in enumerate(raw.decode().splitlines(),1) if re.search(r"\b(run:|uses:|script:|node|npm|npx|python|bash|scripts/|github\.|core\.|vercel|git )",line)]
            workflows.append({**entry, "operations": operations})
    result = {"checked_at":now(), "base":BASE, "programs":programs, "pages":pages, "workflows":workflows}
    result["summary"] = {"program_files":len(programs), "html_pages":len(pages), "executable_inline_blocks":sum(1 for p in pages for s in p["scripts"] if s["executable"] and not s["src"]), "inline_lines":sum(s["inline_lines"] for p in pages for s in p["scripts"] if s["executable"] and not s["src"]), "inline_event_handlers":sum(len(p["inline_handlers"]) for p in pages), "workflows":len(workflows)}
    save("entrypoint-inventory.json",result)
    print(json.dumps(result["summary"],indent=2))
    for page in pages:
        inline=[s for s in page["scripts"] if s["executable"] and not s["src"]]
        if inline or page["inline_handlers"]:
            print(page["path"], "inline:", ", ".join(f"L{s['line']} ({s['inline_lines']} lines)" for s in inline), "handlers:", len(page["inline_handlers"]))


UNITS = [
    "api-shared-rs", "server-rs", "api-rs", "functions-rs", "deep-json-rs", "domain-core", "cli-bridge",
    "domain/tooling/extract-rs", "domain/tooling/extract-files-rs", "tools-rs", "ci-rs", "ci-shell-rs", "ci-ops-rs",
    "web-common/tooling/functional-rs", "web-common/tooling/utf16-rs", "web-common/tooling/native-rs", "web-common/tooling/graph-boundary-rs",
    "web-product/generator-check", "web-product/lint-check", "web-product/offline-check",
    "web-product/tooling/build-check", "web-product/tooling/offline-check", "web-product/tooling/release-check",
    "extension/popup-check", "extension/content-check", "extension/icons-check", "desktop/main-check",
    "native-support/proof/owl-rs", "native-support/proof/switch-rs", "native-support/proof/chrome-rs", "native-support/proof/owl-json-rs", "native-support/proof/owl-error-rs"
]


def recording_hashes():
    rows=[]
    for unit in UNITS:
        folder=ROOT/"rust"/unit
        meta_raw, meta_entry=consume(folder/"recorded-from.json", "recording-metadata")
        meta=json.loads(meta_raw)
        raw, entry=consume(folder/"cases.jsonl", "immutable-recording-hash",snapshot=False)
        h=14695981039346656037
        for byte in raw:
            h=((h^byte)*1099511628211)&((1<<64)-1)
        cases=[json.loads(line) for line in raw.splitlines() if line.strip()]
        row={"unit":unit, "path":entry["path"], "sha256":entry["sha256"], "cases":len(cases), "functions":dict(collections.Counter(c.get("fn") for c in cases)), "original_throws":sum("error" in c for c in cases), "recorded_from_sha256":meta_entry["sha256"], "recorded_count":meta.get("cases"), "declared_cases_hash":meta.get("cases_hash"), "computed_fnv1a64":f"{h:016x}", "hash_matches":meta.get("cases_hash")==f"{h:016x}", "count_matches":meta.get("cases")==len(cases)}
        tracked=git("ls-files","--error-unmatch",entry["path"]) if False else b""
        commits=git("log","--format=%H","--reverse","--",entry["path"]).decode().splitlines()
        if commits:
            first=git("show",f"{commits[0]}:{entry['path']}")
            row.update({"first_recorded_commit":commits[0], "first_commit_sha256":hashlib.sha256(first).hexdigest(), "unchanged_from_first_commit":first==raw})
        rows.append(row)
    prefixes=[]
    for label,unit in [("native","server-rs"),("api","api-rs"),("functions","functions-rs")]:
        old, old_entry=consume(f"rust/characterization/{label}-cases-before-json.jsonl", "immutable-prefix-original",snapshot=False)
        new,new_entry=consume(f"rust/{unit}/cases.jsonl", "immutable-prefix-current",snapshot=False)
        prefixes.append({"unit":unit,"before_sha256":old_entry["sha256"],"current_sha256":new_entry["sha256"],"before_cases":len(old.splitlines()),"current_cases":len(new.splitlines()),"raw_prefix_unchanged":new.startswith(old),"line_prefix_unchanged":new.splitlines()[:len(old.splitlines())]==old.splitlines()})
    save("recording-integrity.json",{"checked_at":now(),"hash_algorithm":"FNV-1a 64-bit independently calculated; full SHA256 also retained", "units":rows,"immutable_prefixes":prefixes})
    print(json.dumps({"units":len(rows),"cases":sum(r["cases"] for r in rows),"mismatches":[r for r in rows if not(r["hash_matches"] and r["count_matches"])],"prefixes":prefixes},indent=2))
    for row in rows:
        print(row["unit"], row["cases"], row["sha256"], "FNV/count match:",row["hash_matches"] and row["count_matches"],"first commit unchanged:",row.get("unchanged_from_first_commit","uncommitted"))


ARTIFACTS = {
    "site_existing": "rust/dist/site",
    "site_integration": "rust/dist/site-integration",
    "extension": "rust/extension/dist",
    "offline": "rust/web-product/offline-dist",
    "vercel_linux": "rust/vercel/dist/build-output-final/.vercel/output",
    "vercel_development": "rust/vercel/dist/dev-build-output-final/.vercel/output",
    "cloudflare_project_assets": "rust/cloudflare/dist/project-final/public",
    "cloudflare_final_loader": "rust/cloudflare/dist/dry-run-output",
    "windows_portable": "rust/desktop/dist/krds-offline-windows-x64",
}


def artifacts():
    bundles=[]
    for label, relative in ARTIFACTS.items():
        root=ROOT/relative
        if not root.is_dir():
            bundles.append({"label":label,"root":relative,"exists":False})
            continue
        rows, html_issues, imports = [], [], []
        for path in sorted(root.rglob("*")):
            if not path.is_file() or path.is_symlink():
                continue
            if "node_modules" in path.parts or "target" in path.parts:
                continue
            raw,entry=consume(path,"artifact-inventory:"+label,snapshot=path.suffix in {".js",".html",".toml",".json"})
            row={"path":str(path.relative_to(root)),"sha256":entry["sha256"],"bytes":len(raw)}
            rows.append(row)
            if path.suffix == ".html":
                parser=Scripts();parser.feed(raw.decode())
                extra=[s for s in parser.scripts if s["type"].strip().lower() not in {"application/json","application/ld+json"} and (not s["src"] or not re.search(r"(?:wasm/boot\.js|popup-loader\.js|offline-loader\.js)$",s["src"]))]
                if extra or parser.handlers:
                    html_issues.append({"path":row["path"],"scripts":extra,"handlers":parser.handlers})
            elif path.suffix == ".js":
                text=raw.decode(errors="replace")
                lines=[{"line":i,"text":line[:500]} for i,line in enumerate(text.splitlines(),1) if re.search(r"\bimport\b|\brequire\(|\bexport .*from|eval\(|new Function|child_process",line)]
                imports.append({**row,"bindings_marker":bool(re.search(r"__wbindgen|__wbg_",text)),"literal_imports_or_dynamic_code":lines})
        by_path={row["path"]:row for row in rows}
        checks=[]
        for manifest_path in sorted(root.rglob("rust-assets.json")):
            raw,entry=consume(manifest_path,"artifact-manifest-validation")
            manifest=json.loads(raw)
            parent=manifest_path.parent
            discrepancies=[]
            for asset in manifest.get("assets",[]):
                relative_asset=str((parent/asset["path"]).relative_to(root))
                actual=by_path.get(relative_asset)
                if actual is None or actual["sha256"]!=asset["sha256"] or actual["bytes"]!=asset["bytes"]:
                    discrepancies.append({"path":relative_asset,"declared":asset,"actual":actual})
            checks.append({"path":entry["path"],"sha256":entry["sha256"],"pages":manifest.get("pages"),"assets":len(manifest.get("assets",[])),"authored_product_javascript_claim":manifest.get("authored_product_javascript"),"original_runtime_fallbacks_claim":manifest.get("original_runtime_fallbacks"),"discrepancies":discrepancies})
        bundles.append({"label":label,"root":relative,"exists":True,"files":rows,"manifest_checks":checks,"html_issues":html_issues,"runtime_javascript":imports,"aggregate_sha256":hashlib.sha256(json.dumps(rows,sort_keys=True).encode()).hexdigest()})
    save("artifact-state.json",{"checked_at":now(),"head":git("rev-parse","HEAD").decode().strip(),"qualification":"Current working inputs only; active common/release workers and primary final assembly have not been treated as final artifacts", "bundles":bundles})
    for bundle in bundles:
        print(json.dumps({k:v for k,v in bundle.items() if k not in {"files","runtime_javascript"}},ensure_ascii=False))
        for script in bundle.get("runtime_javascript",[]):
            print("  JS",script["path"],script["sha256"],"bindings:",script["bindings_marker"],"imports:",len(script["literal_imports_or_dynamic_code"]))


def gates():
    roots=[ROOT/"rust"/u for u in UNITS]
    extra=[ROOT/"rust/characterization",ROOT/"rust/web-product/evidence",ROOT/"rust/extension/evidence",ROOT/"rust/desktop/evidence",ROOT/"rust/web-common/characterization"]
    records=[]
    for folder in roots+extra:
        for path in sorted(folder.glob("*")):
            if not path.is_file() or not re.search(r"(?:gate|diff|replay|shadow|bench).*(?:\.log|\.json)$",path.name):
                continue
            raw,entry=consume(path,"saved-validation-results")
            row={"path":entry["path"],"sha256":entry["sha256"],"bytes":len(raw)}
            if path.suffix==".json":
                try:
                    value=json.loads(raw)
                    if isinstance(value,dict):
                        row["summary"]={k:v for k,v in value.items() if k in {"summary","passed","total","failed","ok","calls","mismatches","fallback","skipped","build","gate","units","verdict","schema"}}
                        if "checks" in value:
                            row["checks"]=[{k:v for k,v in check.items() if k in {"name","check","status","passed","message","detail"}} for check in value["checks"]]
                    else:
                        row["top_level"]="array"
                        row["elements"]=len(value)
                except (ValueError,TypeError):
                    row["parse_failure"]=True
            else:
                row["significant_lines"]=[{"line":i,"text":line} for i,line in enumerate(raw.decode(errors="replace").splitlines(),1) if re.search(r"Gate |behavior|coverage|assertions|tests |[0-9]+/[0-9]+|test result:|failed|mismatches|fallback",line,re.I)]
            records.append(row)
    save("saved-validation-results.json",{"checked_at":now(),"records":records,"qualification":"Read existing reports without rerunning mutable gate/record/packaging commands. Historical failing results remain distinct from later passing outputs."})
    print("Saved result files inspected:",len(records))
    for row in records:
        if re.search(r"(final-gate|completion|gate\.log|gate\.json|transport-diff|ci-ops|diff-final)",row["path"]):
            print(json.dumps(row,ensure_ascii=False))


if __name__ == "__main__":
    parser=argparse.ArgumentParser();parser.add_argument("command",choices=["inventory","recordings","artifacts","gates"])
    choice=parser.parse_args().command
    {"inventory":inventory,"recordings":recording_hashes,"artifacts":artifacts,"gates":gates}[choice]()
