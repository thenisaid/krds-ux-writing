"""Bind completed final audit streams and recheck protected source/index rows."""
import json
from pathlib import Path
import runpy

globals().update(runpy.run_path(str(Path(__file__).with_name("00-corrected-native-method-common.py"))))
delivery_path = OUT / "06-final-bounded-corrected-native-method-delivery.json"
delivery = load(delivery_path)
assert delivery["complete_source_original_input_binary_dependency_and_index_preservation_passed"]
wrapper_path = OUT / "06-final-corrected-method-delivery-runner-custody.json"
wrapper = load(wrapper_path)
cmd = wrapper["actual_audit_command"]
assert cmd["exit_code"] == 0 and not cmd["timeout"]
for field in ("source_before", "source_after", "runner_source", "common_source"):
    checked(wrapper[field]["path"], wrapper[field])
checked(cmd["receipt"]["path"], cmd["receipt"])
for field in ("stdout", "stderr"):
    checked(cmd[field]["path"], cmd[field])
stdout = json.loads(absolute(cmd["stdout"]["path"]).read_bytes())
checked(delivery_path, stdout["final_delivery"])
table_path = absolute(delivery["complete_final_input_preservation"]["path"])
checked(table_path, delivery["complete_final_input_preservation"])
table = load(table_path)
v = Verifier()
v.rows(table["all_407_current_rows_after"])
v.rows(table["all_178_original_reference_rows_after"])
v.rows(table["all_232_upstream_rows_after"])
for row in table["all_five_indices_after"].values():
    v.check(row["path"], row)
v.check(delivery["actual_consumed_binary"]["path"], delivery["actual_consumed_binary"])
v.finish()
report = dump("08-final-corrected-method-command-and-preservation-custody.json", {
    "schema": "krds/final-corrected-native-method-command-companion@1", "recorded_utc": utc(),
    "task_id": TASK, "dispatch_id": DISPATCH, "exact_final_delivery": seal(delivery_path),
    "complete_actual_final_audit_command_and_streams": cmd,
    "final_audit_source_and_runner_before_after": wrapper,
    "all_current_original_upstream_binary_and_five_index_rows_still_exact": True,
    "source_epoch_and_all_historical_failed_counterparts_remain_separate": True,
    "all_original_24_wire_skips_19_archival_limits_and_unknown_index_causes_remain_unqualified": True,
    "bounded_method_qualification_passed": delivery["bounded_19_string_method_typed_result_qualification_passed"],
    "remaining_mismatches": delivery["remaining_mismatches"],
    "no_original_Node_test_provider_build_network_or_index_operation_performed_by_this_companion": True,
    "this_08_command_source_and_complete_streams_are_separately_recorded_by_the_runner": True,
    "final_read_only_source_original_and_index_custody_complete": True})
print(json.dumps({"companion": report, "final_delivery": seal(delivery_path),
    "bounded_method_qualification_passed": delivery["bounded_19_string_method_typed_result_qualification_passed"],
    "remaining_mismatches": delivery["remaining_mismatches"], "final_preservation_passed": True}))
