"""Compare actual typed native returns without invoking Node or an original."""
from collections import defaultdict
import json
from pathlib import Path
import runpy

globals().update(runpy.run_path(str(Path(__file__).with_name("00-corrected-native-method-common.py"))))
baseline_path = OUT / "01-frozen-corrected-source-originals-and-five-indices.json"
execution_path = OUT / "04-actual-corrected-native-method-execution-custody.json"
baseline, execution = load(baseline_path), load(execution_path)
assert execution["actual_native_execution_completed"]
cmd = execution["actual_command"]
for field in ("stdout", "stderr"):
    checked(cmd[field]["path"], cmd[field])
payload = json.loads(absolute(cmd["stdout"]["path"]).read_bytes())
assert payload == execution["actual_payload"]
old_baseline = load(OLD / "01-frozen-primary-candidate-original-native-source-tool-input-and-index-baseline.json")
old_node_path = absolute(baseline["reused_36_actual_Node_observations_receipt"]["path"])
checked(old_node_path, baseline["reused_36_actual_Node_observations_receipt"])
old_node = load(old_node_path)
prior_node_path = absolute(baseline["retained_previous_Node_get_receipt"]["path"])
checked(prior_node_path, baseline["retained_previous_Node_get_receipt"])
prior_node = load(prior_node_path)["runtime_results"]["Node"]
for entry in (old_node, prior_node):
    for field in ("stdout", "stderr"):
        checked(entry["actual_command"][field]["path"], entry["actual_command"][field])
    assert json.loads(absolute(entry["actual_command"]["stdout"]["path"]).read_bytes()) == entry["actual_payload"]
old_native = load(OLD / "06-actual-shared-Rust-facade-method-execution-and-consumed-binary-custody.json")
checked(OLD / "06-actual-shared-Rust-facade-method-execution-and-consumed-binary-custody.json",
    {"bytes": 587240, "mode": 0o644, "sha256": "2136dfaafd1aae1e0000377f61509e03e6f461308ed9422f7f5d609e94976023"})
for field in ("stdout", "stderr"):
    checked(old_native["actual_command"][field]["path"], old_native["actual_command"][field])
assert json.loads(absolute(old_native["actual_command"]["stdout"]["path"]).read_bytes()) == old_native["actual_payload"]

def pairs(rows, keys):
    grouped = defaultdict(list)
    for row in rows:
        grouped[tuple(row[key] for key in keys)].append(row)
    result = {}
    for key, pair in grouped.items():
        pair.sort(key=lambda row: row["repeat"])
        assert [row["repeat"] for row in pair] == [0, 1], key
        assert {k: v for k, v in pair[0].items() if k != "repeat"} == {k: v for k, v in pair[1].items() if k != "repeat"}, key
        result[key] = pair
    return result

actual = pairs(payload["observations"], ("label", "profile"))
old_actual = pairs(old_native["actual_payload"]["observations"], ("label", "profile"))
node_actual = pairs(old_node["actual_payload"]["observations"], ("label",))
get_actual = pairs([row for row in prior_node["actual_payload"]["observations"] if row["label"] == "unrecorded-lowercase-get-body-order"], ("label",))
assert (len(actual), len(node_actual), len(get_actual)) == (38, 18, 1)
rows = []
mismatches = []
resolved_admission_pairs = 0
method_labels = {entry["method_literal"]: entry["label"] for entry in baseline["all_19_literal_control_metadata"]}
for literal in baseline["all_19_literal_control_metadata"]:
    method, label = literal["method_literal"], literal["label"]
    input_seal = checked(literal["exact_literal_input"]["path"], literal["exact_literal_input"])
    raw = absolute(input_seal["path"]).read_bytes()
    node_pair = get_actual[("unrecorded-lowercase-get-body-order",)] if method == "get" else node_actual[(label,)]
    node_first = node_pair[0]
    assert node_first["original_literal_method_or_POST"] == method
    assert not node_first["handler_dispatches"] and not node_first["outbound_requests"]
    result_profiles = {}
    for profile in ("vercel", "cloudflare"):
        pair = actual[(label, profile)]
        first = pair[0]
        assert first["actual_literal_raw_UTF8"].encode() == raw
        assert first["actual_input_value"] == json.loads(raw)
        result = first["native_result"]
        assert result["exception_name"] is None and result["exception_message"] is None
        failures = []
        if not node_first["construction_completed"]:
            node_error = node_first["construction_error"]
            expected = node_error["name"] + ": " + node_error["message"]
            if result["rust_result_variant"] != "Err" or result.get("actual_error_String") != expected:
                failures.append("Typed Err must retain exact TypeError prefix and observed Node message")
            else:
                resolved_admission_pairs += 1
            effects_boundary = {"effect_vector_returned": False,
                "source_guard_returns_before_KV_and_response_preparation": True,
                "internal_effect_trace_observed": False}
        else:
            if result["rust_result_variant"] != "Ok":
                failures.append("Node accepted the exact unchanged constructor input")
            else:
                if result["actual_value"]["effects"] != []:
                    failures.append("Accepted control returns unexpected effects")
                previous = old_actual[(label, profile)][0]["native_result"]
                if profile == "vercel" and method in ("post", "PoST", "options", "oPtIoNs"):
                    canonical = "POST" if method in ("post", "PoST") else "OPTIONS"
                    previous = old_actual[(method_labels[canonical], profile)][0]["native_result"]
                if result != previous:
                    failures.append("Full result differs from the retained source-required accepted canonical/original control")
            effects_boundary = {"effect_vector_returned": result["rust_result_variant"] == "Ok",
                "actual_effects": result.get("actual_value", {}).get("effects"),
                "internal_effect_trace_observed": False}
        for failure in failures:
            mismatches.append({"method": method, "profile": profile, "requirement": failure, "actual": result})
        result_profiles[profile] = {"actual_repeat_pair": pair, "requirements_passed": not failures,
            "requirement_mismatches": failures, "effects_observation_boundary": effects_boundary}
    rows.append({"method_literal": method, "exact_literal_input": input_seal,
        "retained_actual_Node_repeat_pair": node_pair, "profiles": result_profiles})

normalizations = []
resolved_normalization_pairs = 0
for canonical, variants in (("POST", ("post", "PoST")), ("OPTIONS", ("options", "oPtIoNs"))):
    for variant in variants:
        expected = actual[(method_labels[canonical], "vercel")][0]["native_result"]
        observed = actual[(method_labels[variant], "vercel")][0]["native_result"]
        equal_result = observed == expected and observed["rust_result_variant"] == "Ok"
        if equal_result:
            resolved_normalization_pairs += 1
        else:
            mismatches.append({"method": variant, "profile": "vercel", "requirement": "Full accepted POST/OPTIONS normalized results must equal uppercase control", "actual": observed})
        normalizations.append({"variant": variant, "canonical": canonical,
            "actual_canonical_result": expected, "actual_variant_result": observed,
            "full_result_equality_passed": equal_result,
            "original_handler_reads_normalized_Request_method": True,
            "new_original_handler_or_provider_dispatch_execution": False})

port_binding = baseline["all_38_exact_source_bindings"]["rust/server-rs/src/port.rs"]
port_path = absolute(port_binding["working_source"]["immutable_copy"]["path"])
checked(port_path, port_binding["working_source"]["immutable_copy"])
port = port_path.read_text()
assert '["DELETE", "GET", "HEAD", "OPTIONS", "POST", "PUT"]' in port
assert "candidate| method.eq_ignore_ascii_case(candidate)" in port
assert ".unwrap_or(method.as_str())" in port
patch_custom = []
for method in ("PATCH", "pAtCh", "xMiXeD"):
    observed_node = node_actual[(method_labels[method],)][0]["request_state"]["method"]
    assert observed_node == method
    patch_custom.append({"literal": method, "actual_retained_Node_Request_method": observed_node,
        "native_normalization_allowlist_excludes_method": True,
        "native_internal_Request_method_directly_instrumented": False,
        "actual_native_full_results_equal_retained_unchanged_results": all(actual[(method_labels[method], profile)][0]["native_result"] == old_actual[(method_labels[method], profile)][0]["native_result"] for profile in ("vercel", "cloudflare"))})
cloudflare_options = {method: actual[(method_labels[method], "cloudflare")][0]["native_result"] for method in ("options", "oPtIoNs", "OPTIONS")}
assert cloudflare_options["OPTIONS"]["actual_value"]["responses"][0]["status"] == 204
assert all(cloudflare_options[method]["actual_value"]["responses"][0]["status"] == 400 for method in ("options", "oPtIoNs"))
old_delivery = load(absolute(baseline["old_failed_delivery"]["path"]))
limits = [
    "Only the 19 retained literal string-method controls are executed here, with two profiles and two repeats. Additional raw non-string method values, KV-bearing controls and the primary's 900 original records/regressions are separate execution boundaries.",
    "The corrected working port is a separately frozen unpublished source epoch; published edf9d3c still contains the older port. No hosted-head or bootstrap ELF qualification follows from this macOS binding-free probe.",
    "The 16 Err calls return a String with the exact TypeError prefix/message. They return no effect vector or JavaScript Error object; pre-effect ordering is bound to source, not invented internal runtime instrumentation.",
    "The 60 Ok calls return complete actual values and effect arrays. Full accepted normalized Vercel results equal their canonical controls; these literal inputs contain no KV configuration, so native KV eligibility is source reviewed and no fresh KV effect execution is claimed.",
    "PATCH/custom method preservation is source bound and agrees with retained Node Request methods and unchanged native outputs. An internal native Request.method/bodyUsed/reader property is not directly observed.",
    "Original Cloudflare callback selection remains based on the raw method, separately from constructed Request method normalization; lower/mixed OPTIONS remain POST callback controls.",
    "No Node controls, original handlers, recordings, original 33/6239 gates, browsers or provider HTTP transport are rerun. All 24 historical wire fixtures remain skipped and all 19 inherited archival limits remain unqualified.",
    "The two original unknown-cause index custody refusals, missing historical physical snapshots and all earlier failed method observations remain failed; current typed-result matches do not retroactively qualify them.",
]
report = dump("05-corrected-method-comparison-and-scoped-result-qualification.json", {
    "schema": "krds/corrected-native-method-actual-typed-result-comparison@1", "recorded_utc": utc(),
    "task_id": TASK, "dispatch_id": DISPATCH, "exact_source_epoch": seal(baseline_path),
    "actual_execution_custody": seal(execution_path), "working_port_sha256": baseline["working_port_sha256"],
    "retained_Node_36_observations_and_get_pair_reused_without_execution": True,
    "all_76_calls_and_38_pairs_identical_in_every_field_except_repeat": True,
    "all_19_method_input_and_output_comparisons": rows,
    "resolved_new_epoch_constructor_pairs": resolved_admission_pairs,
    "resolved_new_epoch_Vercel_normalization_pairs": resolved_normalization_pairs,
    "full_Vercel_accepted_normalized_method_comparisons": normalizations,
    "actual_raw_Cloudflare_OPTIONS_selection_results": cloudflare_options,
    "PATCH_and_custom_source_Node_and_output_requirements": patch_custom,
    "all_actual_remaining_mismatches": mismatches,
    "old_eight_admission_and_four_normalization_failures_remain_failed": True,
    "old_failed_delivery": baseline["old_failed_delivery"], "old_failed_companion": baseline["old_failed_companion"],
    "all_24_historical_wire_skips_remain_unexecuted": old_delivery["all_24_original_provider_skip_requirements_remain_unexecuted"],
    "all_19_inherited_limits_preserved_verbatim_unqualified": old_delivery["all_19_inherited_limits_preserved_verbatim_and_unqualified"],
    "all_current_scope_clarifications_and_limits": limits,
    "bounded_19_string_method_typed_result_qualification_passed": not mismatches and resolved_admission_pairs == 8 and resolved_normalization_pairs == 4,
    "new_source_whole_migration_provider_physical_Error_or_fresh_HEAD_qualified": False,
})
print(json.dumps({"comparison": report, "resolved_constructor_pairs": resolved_admission_pairs,
    "resolved_Vercel_normalization_pairs": resolved_normalization_pairs, "remaining_mismatches": mismatches,
    "actual_native_pairs": 38, "Node_reexecuted": False}))
