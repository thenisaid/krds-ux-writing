"""Compare 25 exact string/array inputs without running Node or originals."""
from collections import defaultdict
import json
from pathlib import Path
import runpy

globals().update(runpy.run_path(str(Path(__file__).with_name("00-corrected-native-method-common-3.py"))))
baseline_path = OUT / "01-frozen-corrected-source-originals-and-five-indices.json"
execution_path = OUT / "04-actual-corrected-native-method-execution-custody.json"
baseline, execution = load(baseline_path), load(execution_path)
assert execution["actual_native_execution_completed"]
cmd = execution["actual_command"]
for field in ("stdout", "stderr"):
    checked(cmd[field]["path"], cmd[field])
payload = json.loads(absolute(cmd["stdout"]["path"]).read_bytes())
assert payload == execution["actual_payload"] and payload["actual_facade_call_count"] == 100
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
array_stdout = baseline["retained_array_Node_stdout"]
array_stderr = baseline["retained_array_Node_stderr"]
checked(array_stdout["path"], array_stdout)
checked(array_stderr["path"], array_stderr)
array_payload = json.loads(absolute(array_stdout["path"]).read_bytes())
assert array_payload == baseline["retained_array_Node_12_observations_and_6_pairs"]
old_native_path = OLD / "06-actual-shared-Rust-facade-method-execution-and-consumed-binary-custody.json"
checked(old_native_path, {"bytes": 587240, "mode": 0o644,
    "sha256": "2136dfaafd1aae1e0000377f61509e03e6f461308ed9422f7f5d609e94976023"})
old_native = load(old_native_path)
for field in ("stdout", "stderr"):
    checked(old_native["actual_command"][field]["path"], old_native["actual_command"][field])
assert json.loads(absolute(old_native["actual_command"]["stdout"]["path"]).read_bytes()) == old_native["actual_payload"]

def pairs(rows, keys):
    groups = defaultdict(list)
    for row in rows:
        groups[tuple(row[key] for key in keys)].append(row)
    result = {}
    for key, pair in groups.items():
        pair.sort(key=lambda row: row["repeat"])
        assert [row["repeat"] for row in pair] == [0, 1], key
        assert {k: v for k, v in pair[0].items() if k != "repeat"} == {k: v for k, v in pair[1].items() if k != "repeat"}, key
        result[key] = pair
    return result

actual = pairs(payload["observations"], ("label", "profile"))
old_actual = pairs(old_native["actual_payload"]["observations"], ("label", "profile"))
node_actual = pairs(old_node["actual_payload"]["observations"], ("label",))
get_actual = pairs([row for row in prior_node["actual_payload"]["observations"] if row["label"] == "unrecorded-lowercase-get-body-order"], ("label",))
array_actual = pairs(array_payload["actual_records"], ("label",))
assert (len(actual), len(node_actual), len(get_actual), len(array_actual)) == (50, 18, 1, 6)
labels = {row["control_key"]: row["label"] for row in baseline["all_25_literal_control_metadata"]}
rows, mismatches = [], []
old_admission_matches = 0
array_admission_matches = 0
accepted_effect_vectors = 0
rejected_calls = 0
for literal in baseline["all_25_literal_control_metadata"]:
    key, label = literal["control_key"], literal["label"]
    input_seal = checked(literal["exact_literal_input"]["path"], literal["exact_literal_input"])
    raw = absolute(input_seal["path"]).read_bytes()
    is_array = literal["method_kind"] == "array"
    if is_array:
        retained_pair = array_actual[(label,)]
        node_pair = [record["actual_constructor_observation"] for record in retained_pair]
        assert all(record["exact_input"] == json.loads(raw) for record in retained_pair)
        assert all(record["raw_exact_GET_or_HEAD_body_omission"] is False for record in retained_pair)
        assert all(record["raw_Cloudflare_callback_selection"] == "POST" for record in retained_pair)
    else:
        retained_pair = get_actual[("unrecorded-lowercase-get-body-order",)] if key == "get" else node_actual[(label,)]
        node_pair = retained_pair
    node_first = node_pair[0]
    assert node_first["original_literal_method_or_POST"] == literal["method_literal"]
    assert not node_first["handler_dispatches"] and not node_first["outbound_requests"]
    profiles = {}
    for profile in ("vercel", "cloudflare"):
        pair = actual[(label, profile)]
        first = pair[0]
        assert first["actual_literal_raw_UTF8"].encode() == raw
        assert first["actual_input_value"] == json.loads(raw)
        result = first["native_result"]
        assert result["exception_name"] is None and result["exception_message"] is None
        failures = []
        if not node_first["construction_completed"]:
            expected_error = node_first["construction_error"]["name"] + ": " + node_first["construction_error"]["message"]
            if result["rust_result_variant"] != "Err" or result.get("actual_error_String") != expected_error:
                failures.append("Exact typed TypeError prefix/message must match retained constructor rejection")
            elif is_array:
                array_admission_matches += 1
            else:
                old_admission_matches += 1
            rejected_calls += len(pair)
            effects = {"effect_vector_returned": False,
                "source_guard_returns_before_KV_and_prepare": True, "internal_effect_or_phase_trace_observed": False}
        else:
            if result["rust_result_variant"] != "Ok":
                failures.append("Retained Node accepted this exact input")
            else:
                accepted_effect_vectors += len(pair)
                if result["actual_value"]["effects"] != []:
                    failures.append("Complete accepted result has unexpected effects")
                if is_array:
                    normalized = node_first["request_state"]["method"]
                    reference_key = "POST" if profile == "cloudflare" else normalized
                    expected_result = actual[(labels[reference_key], profile)][0]["native_result"]
                elif profile == "vercel" and key in ("post", "PoST", "options", "oPtIoNs"):
                    reference_key = "POST" if key in ("post", "PoST") else "OPTIONS"
                    expected_result = old_actual[(labels[reference_key], profile)][0]["native_result"]
                else:
                    expected_result = old_actual[(label, profile)][0]["native_result"]
                if result != expected_result:
                    failures.append("Complete result differs from source-required canonical/original dispatch control")
            effects = {"effect_vector_returned": result["rust_result_variant"] == "Ok",
                "actual_effects": result.get("actual_value", {}).get("effects"), "internal_effect_trace_observed": False}
        for failure in failures:
            mismatches.append({"control_key": key, "profile": profile, "requirement": failure, "actual": result})
        profiles[profile] = {"actual_repeat_pair": pair, "requirements_passed": not failures,
            "requirement_mismatches": failures, "effects_boundary": effects}
    rows.append({"control_key": key, "method_kind": literal["method_kind"], "method_literal": literal["method_literal"],
        "exact_input": input_seal, "retained_complete_Node_record_pair": retained_pair,
        "actual_nested_Node_constructor_observation": node_first, "profiles": profiles})

normalizations = []
normalization_matches = 0
for canonical, variants in (("POST", ("post", "PoST")), ("OPTIONS", ("options", "oPtIoNs"))):
    for variant in variants:
        expected = actual[(labels[canonical], "vercel")][0]["native_result"]
        observed = actual[(labels[variant], "vercel")][0]["native_result"]
        matched = observed == expected and observed["rust_result_variant"] == "Ok"
        if matched:
            normalization_matches += 1
        else:
            mismatches.append({"control_key": variant, "profile": "vercel", "requirement": "Full normalized result equality", "actual": observed})
        normalizations.append({"variant": variant, "canonical": canonical,
            "actual_canonical_result": expected, "actual_variant_result": observed, "full_result_equality": matched})

port_binding = baseline["all_38_exact_source_bindings"]["rust/server-rs/src/port.rs"]["working_source"]["immutable_copy"]
checked(port_binding["path"], port_binding)
port = absolute(port_binding["path"]).read_text()
for literal_source in (
    '["DELETE", "GET", "HEAD", "OPTIONS", "POST", "PUT"]',
    'let raw_method_is_string = js::string_units(&raw_method).is_some();',
    'let omit_body = raw_method_is_string && matches!(method.as_str(), "GET" | "HEAD");',
    'if matches!(normalized_method, "GET" | "HEAD") && !omit_body',
    'Platform::Vercel => normalized_method,',
    'Platform::Cloudflare if raw_method_is_string && method == "OPTIONS" => "OPTIONS",',
    'Platform::Cloudflare => "POST",',
    '.unwrap_or(method.as_str())',
):
    assert literal_source in port, literal_source
patch_custom = []
for method in ("PATCH", "pAtCh", "xMiXeD"):
    observed_node = node_actual[(labels[method],)][0]["request_state"]["method"]
    assert observed_node == method
    patch_custom.append({"literal": method, "actual_retained_Node_Request_method": observed_node,
        "normalization_allowlist_excludes_method": True,
        "actual_native_full_results_equal_retained_results": all(actual[(labels[method], profile)][0]["native_result"] == old_actual[(labels[method], profile)][0]["native_result"] for profile in ("vercel", "cloudflare")),
        "physical_native_Request_method_property_observed": False})
cloudflare_options = {key: actual[(labels[key], "cloudflare")][0]["native_result"] for key in
    ("options", "oPtIoNs", "OPTIONS", "array-OPTIONS", "array-options")}
assert cloudflare_options["OPTIONS"]["actual_value"]["responses"][0]["status"] == 204
assert all(cloudflare_options[key]["actual_value"]["responses"][0]["status"] == 400 for key in cloudflare_options if key != "OPTIONS")
old_delivery = load(absolute(baseline["old_failed_delivery"]["path"]))
limits = [
    "This bounded probe executes exactly 19 retained literal string controls and six retained array-method controls, with two profiles and two repeats. No additional method/value grammar or KV-bearing input is executed here.",
    "The 67393952 working port and acf90034 tests form a privately frozen corrected epoch. Published edf9d3c still contains the older port, and the later pipeline guard edit is separately bound; none is a fresh hosted qualification from this probe.",
    "The 28 rejecting calls return typed Err Strings with exact TypeError prefix/message. Err supplies no effect vector or physical JavaScript Error object; ordering before KV/prepare is source bound and has no added internal instrumentation.",
    "The 72 accepted calls return full actual values and empty effect arrays. These inputs lack KV configuration, so actual KV effects and physical transport/reader state remain outside this execution.",
    "The retained array Node wrapper's actual_Vercel_constructed_method field is null because its lookup names an absent field. The complete nested actual_constructor_observation.request_state.method supplies the real constructed Node method; no Vercel adapter execution or field rewrite is claimed.",
    "PATCH/custom spelling is preserved by the six-method normalizer and agrees with retained Node methods and unchanged response results. Cloudflare's internal dispatch description selects POST for non-OPTIONS callbacks; physical Request.method equality is not observed or qualified by returned responses.",
    "Only exact raw string OPTIONS selects the Cloudflare OPTIONS callback. Array OPTIONS and lower/mixed string OPTIONS take the original POST callback path. Host Request normalization alone is not vendor dispatch coverage.",
    "All 24 original provider wire skips and 19 inherited archival limits remain explicitly unqualified. The primary's 900 original record/five regression runs, browser, callback, deadline, original handler and physical wire boundaries are separate and are not rerun by this reviewer.",
    "The f77 source-only raw-value refusal, old eight native admission/four Vercel normalization failures, all reviewer first refusals and both unknown-cause original index refusals remain failed and retained without historical reconstruction.",
]
passed = not mismatches and (old_admission_matches, array_admission_matches, normalization_matches) == (8, 6, 4)
assert rejected_calls == 28 and accepted_effect_vectors == 72
report = dump("05-corrected-method-comparison-and-scoped-result-qualification.json", {
    "schema": "krds/actual-corrected-100-call-native-method-comparison@1", "recorded_utc": utc(),
    "task_id": TASK, "dispatch_id": DISPATCH, "exact_source_epoch": seal(baseline_path),
    "actual_execution_custody": seal(execution_path), "working_port_sha256": baseline["working_port_sha256"],
    "all_retained_36_plus_2_plus_12_Node_observations_reused_without_execution": True,
    "all_100_calls_and_50_pairs_match_every_field_except_repeat": True,
    "all_25_exact_method_input_and_output_comparisons": rows,
    "resolved_new_epoch_constructor_pairs": old_admission_matches,
    "new_array_constructor_pairs_matched": array_admission_matches,
    "resolved_new_epoch_Vercel_normalization_pairs": normalization_matches,
    "actual_rejecting_Err_calls_with_no_returned_effect_vector": rejected_calls,
    "actual_accepted_Ok_calls_with_complete_empty_effect_vectors": accepted_effect_vectors,
    "full_Vercel_accepted_normalized_method_comparisons": normalizations,
    "raw_Cloudflare_string_and_array_OPTIONS_selection_results": cloudflare_options,
    "PATCH_and_custom_source_Node_and_output_requirements": patch_custom,
    "all_actual_remaining_mismatches": mismatches,
    "old_eight_admission_and_four_normalization_failures_remain_failed": True,
    "old_failed_delivery": baseline["old_failed_delivery"], "old_failed_companion": baseline["old_failed_companion"],
    "first_f77_source_only_refusal_preserved_failed": baseline["f77_source_only_refusal"],
    "all_24_historical_wire_skips_remain_unexecuted": old_delivery["all_24_original_provider_skip_requirements_remain_unexecuted"],
    "all_19_inherited_limits_preserved_verbatim_unqualified": old_delivery["all_19_inherited_limits_preserved_verbatim_and_unqualified"],
    "all_current_scope_clarifications_and_limits": limits,
    "bounded_25_string_and_array_method_typed_result_qualification_passed": passed,
    "new_source_whole_migration_provider_physical_Error_or_fresh_HEAD_qualified": False})
print(json.dumps({"comparison": report, "matched_original_constructor_pairs": old_admission_matches,
    "matched_new_array_constructor_pairs": array_admission_matches, "matched_Vercel_normalization_pairs": normalization_matches,
    "remaining_mismatches": mismatches, "actual_native_calls": 100, "actual_native_pairs": 50,
    "Node_reexecuted": False, "bounded_method_qualification_passed": passed}))
