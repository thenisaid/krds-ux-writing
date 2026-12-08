import path from 'node:path';
import { isDeepStrictEqual } from 'node:util';

export function loadHostReference({ options, root, read, bound, sameSeal, manifest, contract, contractSeal }) {
  if (!options['--host-reference']) {
    if (options['--host-reference-sha256']) throw new Error('host reference anchor is missing');
    return null;
  }
  const filename = path.resolve(options['--host-reference']);
  if (!filename.startsWith(path.join(root, 'rust/pipeline/evidence') + path.sep)) throw new Error('host anchor escaped its owner');
  const input = read(filename);
  if (input.seal.sha256 !== options['--host-reference-sha256']) throw new Error('host anchor changed after its before-producer freeze');
  const report = JSON.parse(input.data);
  if (report.schema !== 'krds/source-bound-actual-host-callback-reference@1' || report.passed !== true
      || report.upstream !== manifest.upstream || report.actual_Node_version !== process.version
      || report.actual_V8_version !== process.versions.v8 || report.records !== 1376
      || report.pairs.length !== 688 || report.pairs.some(pair => !pair.complete || !pair.equal)
      || report.native_producer_started !== false || report.original_callback_expected_outputs_injected !== false
      || report.external_or_charged_network_called !== false || report.foreign_original_runtime_executed !== false) {
    throw new Error('incomplete or unqualified actual host original reference');
  }
  bound(report.producer);
  const currentNode = read(process.execPath).seal;
  if (!sameSeal(currentNode, report.actual_Node_executable)) throw new Error('actual host Node changed after the original callbacks');
  if (!report.actual_Node_snapshot || !sameSeal(bound(report.actual_Node_snapshot).seal, currentNode)) {
    throw new Error('actual host Node snapshot differs from the executed runtime');
  }
  const archived = read(path.join(root, 'rust/upstream-reference/fd64901/original-node-launcher.asset'));
  if (!sameSeal(archived.seal, { bytes: 67024, sha256: '722311ef9cea5bae78ad7583b102ba86e2c856893da383530cdc5e93d711442b', mode: 0o644 })) {
    throw new Error('original recorded Node launcher custody differs');
  }
  const originalNode = bound(report.archived_original_Node_executable).seal;
  if (!sameSeal(originalNode, { bytes: archived.seal.bytes, sha256: archived.seal.sha256, mode: 0o555 })) {
    throw new Error('original recorded Node bytes or mode differ from its archived snapshot');
  }
  const sourceManifest = bound(report.source_manifest);
  if (!sameSeal(sourceManifest.seal, { bytes: 59752, sha256: '90c6c328b42ce2723922dd90d920aa21786a25f4c38c570ed7134e7b54f6a696', mode: 0o644 })
      || !sameSeal(bound(report.oracle_contract).seal, contractSeal)
      || !sameSeal(bound(report.recorder).seal, contract.recorder)) throw new Error('actual host original source, contract or recorder differs');
  const referenceRoot = path.dirname(path.resolve(root, report.source_manifest.path));
  if (!referenceRoot.startsWith(path.dirname(filename) + path.sep)) throw new Error('host source layout escaped its anchor');
  if (Object.keys(report.source_files).length !== 232) throw new Error('incomplete host source inventory');
  for (const [relative, expected] of Object.entries(manifest.all_upstream_tracked_files)) {
    const declared = report.source_files[relative];
    if (!declared || path.resolve(root, declared.path) !== path.join(referenceRoot, 'source', relative)
        || !sameSeal(bound(declared).seal, expected)) throw new Error('host original source or mode differs: ' + relative);
  }
  const corpus = bound(report.corpus);
  const rows = corpus.data.toString('utf8').trimEnd().split('\n').map(line => JSON.parse(line));
  if (rows.length !== 1376) throw new Error('actual host corpus lost an unchanged scenario or trial');
  const scenarios = new Map(contract.scenarios.map(scenario => [scenario.id, scenario]));
  const records = new Map();
  const groups = new Map();
  for (const record of rows) {
    if (!scenarios.has(record.case_id) || !['vercel', 'cloudflare'].includes(record.handler)
        || ![1, 2].includes(record.trial) || record.exit_code !== 0 || record.timed_out
        || record.process_error || record.parse_error !== null
        || !isDeepStrictEqual(record.command, [process.execPath, path.join(referenceRoot, 'recorder/record-callback.mjs'),
          path.join(referenceRoot, 'oracle-contract.json'), record.case_id, record.handler])
        || !sameSeal(bound(record.recorder_before).seal, contract.recorder)
        || !sameSeal(bound(record.recorder_after).seal, contract.recorder)
        || !sameSeal(bound(record.contract_before).seal, contractSeal)
        || !sameSeal(bound(record.contract_after).seal, contractSeal)
        || !sameSeal(bound(record.actual_node_before).seal, currentNode)
        || !sameSeal(bound(record.actual_node_after).seal, currentNode)) throw new Error('actual host command or its exact inputs failed');
    const observed = JSON.parse(bound(record.stdout).data);
    bound(record.stderr);
    if (!isDeepStrictEqual(observed, record.actual_callback_observation)
        || observed.scenario_id !== record.case_id || observed.handler !== record.handler
        || observed.native_Node_version !== process.version || !sameSeal(observed.native_Node_executable, currentNode)
        || observed.provider_dispatch_simulated || observed.real_network_performed || observed.network_entrypoint_refusals.length
        || !isDeepStrictEqual(observed.source_before, observed.source_after)) throw new Error('actual host original observation or runtime boundary differs');
    for (const [relative, expected] of Object.entries(contract.explicit_execution_closure)) {
      if (!sameSeal(observed.source_before[relative], expected)) throw new Error('actual host original execution source drift');
    }
    const key = record.case_id + ':' + record.handler + ':' + record.trial;
    if (records.has(key)) throw new Error('duplicate actual host original trial');
    records.set(key, observed);
    const groupKey = record.case_id + ':' + record.handler;
    const group = groups.get(groupKey) ?? [];
    group.push(record);
    groups.set(groupKey, group);
  }
  for (const scenario of contract.scenarios) for (const handler of ['vercel', 'cloudflare']) {
    const group = groups.get(scenario.id + ':' + handler);
    if (!group || group.length !== 2 || group[0].trial === group[1].trial
        || group[0].stdout.sha256 !== group[1].stdout.sha256
        || !isDeepStrictEqual(group[0].actual_callback_observation, group[1].actual_callback_observation)) {
      throw new Error('missing or unequal actual host original pair');
    }
  }
  return { anchor: input.seal, originalNode, records,
    sourceLayout: { reference_root: referenceRoot, source_manifest_sha256: sourceManifest.seal.sha256 } };
}
