import fs from 'node:fs';
import { isDeepStrictEqual } from 'node:util';
import { renderReachedFault, sourceHost } from './07-source-derived-stack-grammar-v2.mjs';
import { renderProfileTrace } from './profile-stack.mjs';

const metadata = JSON.parse(fs.readFileSync(new URL('./06-source-derived-stack-sites-host-flags-v2.json', import.meta.url)));
const builtinFields = site => ({ ...site.display, file: site.location.source_url,
  line: site.location.line, column: site.location.column, is_async: false, is_native: false });
const frameFields = frame => ({ function_name: frame.getFunctionName(), method_name: frame.getMethodName(),
  type_name: frame.getTypeName(), file: frame.getFileName(), line: frame.getLineNumber(), column: frame.getColumnNumber(),
  is_async: frame.isAsync(), is_constructor: frame.isConstructor(), is_native: frame.isNative() });
const requiredHost = () => {
  if (process.version !== sourceHost.Node_version || process.versions.v8 !== sourceHost.V8_version
      || Error.stackTraceLimit !== sourceHost.stack_trace_limit || process.sourceMapsEnabled) {
    throw new Error('fault counterpart requires the bound Node/V8 formatting host');
  }
};

async function witnessedReaderFault(reply, error, delivered) {
  requiredHost();
  if (reply.kind !== 'sse' || !Number.isSafeInteger(delivered) || delivered < 0
      || reply.read_error_after !== delivered || delivered > reply.chunks.length) {
    throw new Error('native read fault does not match the declared mock read operation');
  }
  let offset = 0;
  let reached = null;
  const stream = new ReadableStream({ pull(controller) {
    if (offset === delivered) {
      const previous = Error.prepareStackTrace;
      try {
        Error.prepareStackTrace = (_, frames) => frames.map(frameFields);
        const actual = new Error(error.message);
        const frames = actual.stack;
        const host = frames.filter(frame => frame.file?.startsWith('node:internal/webstreams/'));
        const sites = ['host.stream.invoke-callback', 'host.stream.pull-algorithm', 'host.stream.call-pull',
          'host.stream.pull-steps.empty', 'host.stream.kpull', 'host.stream.reader-read', 'host.stream.public-read'];
        if (host.length !== sites.length) throw new Error('actual host read has an unqualified pull frame chain');
        for (let index = 0; index < sites.length; index += 1) {
          const expected = builtinFields(metadata.source_sites[sites[index]]);
          const actualFields = Object.fromEntries(Object.keys(expected)
            .filter(key => key in host[index]).map(key => [key, host[index][key]]));
          const expectedFields = Object.fromEntries(Object.keys(actualFields).map(key => [key, expected[key]]));
          if (!isDeepStrictEqual(actualFields, expectedFields)) {
            throw new Error('actual polled host read frame differs from compiler-bound site ' + sites[index]);
          }
        }
        reached = { actual_Node_read_frames: host, source_site_ids: sites, delivered_chunks: offset,
          reader_queue_kind: 'empty', stack_formatted_before_controller_error: true,
          controller_desired_size_at_fault: controller.desiredSize, high_water_mark: 0 };
        // Observe the live pull receiver before controller.error clears it.
        controller.error(actual);
      } finally {
        Error.prepareStackTrace = previous;
      }
      return;
    }
    const chunk = Buffer.from(reply.chunks[offset].base64, 'base64');
    if (chunk.length !== reply.chunks[offset].bytes) throw new Error('declared stream bytes differ');
    offset += 1;
    controller.enqueue(chunk);
  } }, { highWaterMark: 0 });
  // The upstream async fetch resolves its Response after the stream start
  // promise; this host operation independently exercises that same phase.
  await Promise.resolve();
  const reader = stream.getReader();
  try {
    for (;;) {
      try {
        const result = await reader.read();
        if (result.done) throw new Error('declared read fault was not reached');
      } catch (failure) {
        if (!reached || failure.name !== 'Error' || failure.message !== error.message) throw failure;
        break;
      }
    }
  } finally {
    reader.releaseLock();
  }
  return reached;
}

function kvPhaseWitness(effect, item, step) {
  const route = effect.kind === 'mock-kv-incr-throw' ? 'kv-incr' : 'kv-expire';
  const declared = item.actual_native_KV_lifecycle.filter(event => event.kind === 'kv-request-declared' && event.route === route);
  if (declared.length !== 1) throw new Error('KV fault lacks its reached production request');
  const id = declared[0].request_id;
  const failed = item.actual_native_KV_lifecycle.filter(event => event.kind === 'kv-request-failed' && event.request_id === id);
  if (failed.length !== 1 || failed[0].actual_transport_failure !== true) throw new Error('KV fault lacks an actual transport failure');
  const declarationOffset = item.actual_native_KV_lifecycle.indexOf(declared[0]);
  const priorReads = item.actual_native_KV_lifecycle.slice(0, declarationOffset)
    .filter(event => event.kind === 'kv-body-read-completed');
  const isIncrement = route === 'kv-incr';
  if (isIncrement ? priorReads.length !== 0
    : priorReads.length !== 1 || priorReads[0].body_read_succeeded !== true || step.mock.kv.incr_result !== 1) {
    throw new Error('KV fault lacks its increment-before-await or expiry-after-JSON phase');
  }
  return { request_id: id, actual_request_declaration: declared[0], actual_transport_failure: failed[0],
    prior_actual_JSON_reads: priorReads, logical_source_phase: isIncrement
      ? 'kv-fetch-before-handler-first-await' : 'kv-fetch-after-increment-json-await' };
}

export async function renderFaultCounterpart(effect, item, step, handler, sourceLayout = null) {
  requiredHost();
  const error = effect.error;
  const fault = error?.native_fault;
  if (!fault || fault.reached_from_actual_local_mock_fault !== true || fault.platform !== handler
      || error.stack !== null || typeof error.name !== 'string' || typeof error.message !== 'string') {
    throw new Error('missing reached native fault identity or constructor values');
  }
  let phase;
  let witness;
  let expected;
  if (effect.kind === 'mock-api-throw') {
    const rawPhase = handler === 'vercel' ? 'background-after-rate-await' : 'background-before-root-await';
    if (fault.site !== 'api-fetch' || fault.phase !== rawPhase || step.mock.api.kind !== 'throw') {
      throw new Error('API fault does not have its actual prepared background fetch phase');
    }
    const timers = item.actual_production_timers;
    if (timers.length !== 1 || timers[0].actual_tokio_sleep !== true || timers[0].actual_waits < 1) {
      throw new Error('API fault lacks a reached production deadline/header operation');
    }
    expected = step.mock_abi.api_error;
    phase = 'handler-resumed-background-fetch-before-await';
    witness = { reached_native_background_phase: rawPhase, actual_production_timer: timers[0] };
  } else if (effect.kind === 'mock-api-stream-error') {
    if (fault.site !== 'api-stream-read' || fault.phase !== (effect.delivered_chunks === 0 ? 'first-pull' : 'pull-after-chunk')) {
      throw new Error('stream fault does not have its actual native read index/phase');
    }
    expected = step.mock_abi.read_error;
    witness = await witnessedReaderFault(step.mock.api, error, effect.delivered_chunks);
    phase = { pull_trigger: 'reader-empty-queue', stack_format_timing: 'before-controller-clear' };
  } else if (effect.kind === 'mock-kv-incr-throw' || effect.kind === 'mock-kv-expire-throw') {
    const increment = effect.kind === 'mock-kv-incr-throw';
    if (handler !== 'vercel' || fault.site !== (increment ? 'kv-increment' : 'kv-expire')
        || fault.phase !== (increment ? 'before-increment-await' : 'after-increment-json-await')) {
      throw new Error('KV fault does not have its source-bound callback phase');
    }
    expected = step.mock_abi.kv_errors[increment ? 'incr' : 'expire'];
    witness = kvPhaseWitness(effect, item, step);
    phase = witness.logical_source_phase;
  } else throw new Error('unqualified native error source');
  if (!isDeepStrictEqual({ name: error.name, message: error.message }, expected)) {
    throw new Error('native reached constructor differs from the declared local mock');
  }
  const traceInput = { schema: 'krds/reached-native-callback-fault-trace@1', fault_site_id: effect.kind,
    platform: handler, constructor: { kind: fault.constructor, name: error.name, message: error.message }, phase };
  const originalTrace = renderReachedFault(traceInput);
  const trace = sourceLayout ? renderProfileTrace(originalTrace, sourceLayout) : originalTrace;
  const { name, message, stack } = trace.recorded_error;
  return { error: { name, message, stack }, witness: { native_fault: fault, reached_phase_witness: witness,
    trace_input: traceInput, compatibility_trace: trace,
    original_callback_or_expected_stack_executed_or_consumed: false } };
}
