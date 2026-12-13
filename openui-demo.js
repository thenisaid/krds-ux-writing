/**
 * openui-demo.js — OpenUI × KRDS 데모 페이지
 *
 * 두 가지 경로로 같은 화면을 그린다.
 *   1) 실시간: POST /api/openui-demo 로 모델이 만든 OpenUI Lang 을 SSE 로 받아
 *      글자가 도착하는 대로 렌더링한다 (isStreaming).
 *   2) 샘플: API 키가 없는 배포에서도 바로 체험할 수 있도록 미리 만들어 둔
 *      OpenUI Lang 프로그램을 같은 방식으로 흘려보낸다. 파싱·렌더링은 두 경우
 *      모두 진짜 파서와 진짜 컴포넌트를 거친다 (가짜 화면이 아니다).
 *
 * 두 경우 모두 krds-lint 가 브라우저에서 실제로 돌아간다.
 */

import React from 'react';
import { createRoot } from 'react-dom/client';
import { Renderer } from '@openuidev/react-lang';
import { krdsLibrary, lintCopy, lintLevelOf, extractCopyFromNodes } from './openui-krds-lib.js';
import { KRDS_SAMPLES, DEFAULT_SAMPLE, findSampleById } from './openui-krds-samples.js';
import { buildKrdsSystemPrompt, KRDS_COMPONENT_NAMES, KRDS_LIBRARY_ID } from './openui-krds-spec.js';

const ENDPOINT = '/api/openui-demo';
const MAX_INPUT = 500;

const h = React.createElement;
const $ = (id) => document.getElementById(id);

const ui = {
  presetList: $('presetList'),
  input: $('copyInput'),
  counter: $('counter'),
  generate: $('generateBtn'),
  stop: $('stopBtn'),
  status: $('statusLine'),
  modeChip: $('modeChip'),
  modeNote: $('modeNote'),
  inputLint: $('inputLint'),
  outputLint: $('outputLint'),
  renderHost: $('renderHost'),
  emptyState: $('emptyState'),
  langView: $('langView'),
  langMeta: $('langMeta'),
  copyLang: $('copyLangBtn'),
  promptView: $('promptView'),
  copyPrompt: $('copyPromptBtn'),
  toast: $('toast'),
};

const state = {
  mode: 'checking', // checking | api | sample | unavailable
  modeReason: '',
  input: DEFAULT_SAMPLE.source,
  sampleId: DEFAULT_SAMPLE.id,
  response: '',
  isStreaming: false,
  phase: 'idle', // idle | generating | done | error
  notice: '',
  parseResult: null,
  generatedLint: null,
};

let reactRoot = null;
let streamAbort = null;
let sampleTimer = null;
let pendingText = '';
let frameHandle = 0;
let lintTimer = 0;
let toastTimer = 0;

// ─────────────────────────────────────────────────────────────────────────────
// 렌더링
// ─────────────────────────────────────────────────────────────────────────────

function renderTree() {
  if (!reactRoot) return;
  reactRoot.render(
    h(Renderer, {
      library: krdsLibrary,
      response: state.response || null,
      isStreaming: state.isStreaming,
      onAction: handleAction,
      onParseResult: (result) => {
        state.parseResult = result;
        updateLangMeta();
      },
    }),
  );
  ui.emptyState.hidden = Boolean(state.response);
}

function updateLangMeta() {
  const result = state.parseResult;
  if (!result || !state.response.trim()) {
    ui.langMeta.textContent = '아직 생성된 프로그램이 없어요.';
    return;
  }
  const parts = ['문장 ' + result.meta.statementCount + '개'];
  if (result.meta.incomplete) parts.push('스트리밍 중');
  if (result.meta.errors.length) parts.push('검증 오류 ' + result.meta.errors.length + '건');
  parts.push(state.response.length.toLocaleString('ko-KR') + '자');
  ui.langMeta.textContent = parts.join(' · ');
}

function setStatus(text, tone) {
  ui.status.textContent = text;
  ui.status.dataset.tone = tone || 'neutral';
}

function showToast(message) {
  ui.toast.textContent = message;
  ui.toast.hidden = false;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => { ui.toast.hidden = true; }, 4200);
}

// ─────────────────────────────────────────────────────────────────────────────
// 입력 쪽 krds-lint
// ─────────────────────────────────────────────────────────────────────────────

function renderLintReport(host, result, options) {
  const opts = options || {};
  host.textContent = '';

  if (!result) {
    const fallback = document.createElement('p');
    fallback.className = 'demo-hint';
    fallback.textContent = 'krds-lint 엔진을 불러오지 못해 검사할 수 없어요.';
    host.append(fallback);
    return;
  }

  const level = lintLevelOf(result.score);
  const head = document.createElement('div');
  head.className = 'lint-head lint-head--' + level.level;

  const score = document.createElement('span');
  score.className = 'lint-score';
  score.textContent = String(result.score);
  const unit = document.createElement('span');
  unit.className = 'lint-unit';
  unit.textContent = '점';
  const counts = document.createElement('span');
  counts.className = 'lint-counts';
  counts.textContent = '오류 ' + result.summary.errors + ' · 경고 ' + result.summary.warnings
    + ' · 안내 ' + result.summary.infos;

  head.append(score, unit, counts);
  host.append(head);

  const issues = result.issues.slice(0, opts.max || 4);
  if (!issues.length) {
    const clean = document.createElement('p');
    clean.className = 'demo-hint';
    clean.textContent = '지적된 표현이 없어요.';
    host.append(clean);
    return;
  }

  const list = document.createElement('ul');
  list.className = 'lint-list';
  for (const issue of issues) {
    const item = document.createElement('li');
    const badge = document.createElement('span');
    badge.className = 'lint-sev lint-sev--' + issue.severity;
    badge.textContent = issue.severity === 'error' ? '오류' : issue.severity === 'warning' ? '경고' : '안내';

    const match = document.createElement('code');
    match.textContent = issue.match;

    const hint = document.createElement('span');
    hint.className = 'lint-hint';
    hint.textContent = String(issue.suggestion || '').replace(/^→\s*/, '');

    item.append(badge, match);

    if (options.apply && issue.applyable && issue.applyText) {
      const apply = document.createElement('button');
      apply.type = 'button';
      apply.className = 'lint-apply';
      apply.textContent = '반영';
      apply.title = '"' + issue.match + '" → "' + issue.applyText + '"';
      apply.addEventListener('click', () => applySuggestion(issue));
      item.append(apply);
    }

    item.append(hint);
    list.append(item);
  }
  host.append(list);

  if (result.issues.length > issues.length) {
    const more = document.createElement('p');
    more.className = 'demo-hint';
    more.textContent = '이 외 ' + (result.issues.length - issues.length) + '건이 더 있어요.';
    host.append(more);
  }
}

function applySuggestion(issue) {
  const index = state.input.indexOf(issue.match);
  if (index === -1) return;
  const next = state.input.slice(0, index) + issue.applyText + state.input.slice(index + issue.match.length);
  setInput(next);
  scheduleInputLint();
}

function scheduleInputLint() {
  clearTimeout(lintTimer);
  lintTimer = setTimeout(refreshInputLint, 220);
}

function refreshInputLint() {
  const text = state.input.trim();
  if (!text) {
    ui.inputLint.textContent = '';
    const hint = document.createElement('p');
    hint.className = 'demo-hint';
    hint.textContent = '문구를 입력하면 바로 검사해요.';
    ui.inputLint.append(hint);
    return;
  }
  renderLintReport(ui.inputLint, lintCopy(text), { apply: true, max: 5 });
}

// ─────────────────────────────────────────────────────────────────────────────
// 생성
// ─────────────────────────────────────────────────────────────────────────────

function setInput(text) {
  state.input = text.slice(0, MAX_INPUT);
  ui.input.value = state.input;
  updateCounter();
}

function updateCounter() {
  const length = state.input.length;
  ui.counter.textContent = length + ' / ' + MAX_INPUT + '자';
  ui.counter.dataset.over = length >= MAX_INPUT ? 'true' : 'false';
}

function resetOutput() {
  state.response = '';
  state.parseResult = null;
  state.generatedLint = null;
  pendingText = '';
  ui.outputLint.textContent = '';
  ui.langView.textContent = '';
  renderTree();
  updateLangMeta();
}

function setStreaming(isStreaming) {
  state.isStreaming = isStreaming;
  ui.stop.disabled = !isStreaming;
  ui.generate.disabled = isStreaming;
  for (const button of ui.presetList.querySelectorAll('button')) button.disabled = isStreaming;
  renderTree();
}

function appendChunk(chunk) {
  pendingText += chunk;
  if (frameHandle) return;
  frameHandle = requestAnimationFrame(() => {
    frameHandle = 0;
    state.response += pendingText;
    pendingText = '';
    ui.langView.textContent = state.response;
    renderTree();
  });
}

function flushChunks() {
  if (pendingText) {
    state.response += pendingText;
    pendingText = '';
  }
  if (frameHandle) {
    cancelAnimationFrame(frameHandle);
    frameHandle = 0;
  }
  ui.langView.textContent = state.response;
  renderTree();
}

async function generate() {
  const text = state.input.trim();
  if (!text) {
    setStatus('검사할 문구를 먼저 입력해 주세요.', 'warn');
    return;
  }
  if (text.length > MAX_INPUT) {
    setStatus('문구는 ' + MAX_INPUT + '자까지 넣을 수 있어요.', 'warn');
    return;
  }

  stopStreaming();
  resetOutput();
  setStreaming(true);
  state.generatedLint = null;
  ui.outputLint.textContent = '';
  setStatus('OpenUI Lang 을 만들고 있어요…', 'busy');

  if (state.mode === 'api') {
    try {
      await streamFromApi(text);
      finishGeneration('모델이 만든 화면이에요. 문안은 krds-lint 로 다시 검사했어요.');
    } catch (error) {
      if (error && error.name === 'AbortError') return;
      const reason = (error && error.message) || '연결하지 못했어요.';
      state.mode = 'sample';
      state.modeReason = reason;
      updateModeChip();
      setStatus('실시간 생성을 쓰지 못해 샘플 프리셋으로 이어서 보여 드릴게요. (' + reason + ')', 'warn');
      runSample(findSampleById(state.sampleId) || DEFAULT_SAMPLE);
    }
    return;
  }

  runSample(findSampleById(state.sampleId) || DEFAULT_SAMPLE);
}

async function streamFromApi(text) {
  const controller = new AbortController();
  streamAbort = controller;

  const response = await fetch(ENDPOINT, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ text }),
    signal: controller.signal,
  });

  if (!response.ok) {
    let detail = 'HTTP ' + response.status;
    try {
      const body = await response.json();
      if (body && body.error) detail = body.error;
    } catch { /* 본문이 JSON 이 아닐 수 있다 */ }
    throw new Error(detail);
  }
  if (!response.body) throw new Error('스트림을 받지 못했어요.');

  const reader = response.body.getReader();
  const decoder = new TextDecoder('utf-8');
  let buffer = '';

  while (true) {
    const { done, value } = await reader.read();
    if (done) break;
    buffer += decoder.decode(value, { stream: true });

    let split = buffer.indexOf('\n\n');
    while (split !== -1) {
      const rawEvent = buffer.slice(0, split);
      buffer = buffer.slice(split + 2);
      handleServerEvent(rawEvent);
      split = buffer.indexOf('\n\n');
    }
  }
}

function handleServerEvent(rawEvent) {
  for (const line of rawEvent.split('\n')) {
    if (!line.startsWith('data:')) continue;
    const payload = line.slice(5).trim();
    if (!payload) continue;

    let event;
    try {
      event = JSON.parse(payload);
    } catch {
      continue;
    }

    if (event.type === 'chunk') {
      appendChunk(event.text);
    } else if (event.type === 'lint') {
      renderLintReport(ui.inputLint, event.result, { apply: false, max: 5 });
    } else if (event.type === 'meta') {
      if (event.library && event.library !== KRDS_LIBRARY_ID) {
        showToast('서버 라이브러리(' + event.library + ')와 화면 라이브러리가 달라요. 컴포넌트가 빠질 수 있어요.');
      }
    } else if (event.type === 'error') {
      throw new Error(event.message || '생성을 마치지 못했어요.');
    }
  }
}

function runSample(sample) {
  stopStreaming();
  resetOutput();
  state.sampleId = sample.id;
  updatePresetSelection();
  setInput(sample.source);
  refreshInputLint();

  const program = sample.program;
  let cursor = 0;
  state.isStreaming = true;
  state.phase = 'generating';
  ui.stop.disabled = false;
  ui.generate.disabled = true;
  setStatus('샘플 프리셋 "' + sample.label + '" 을(를) 스트리밍하고 있어요…', 'busy');

  clearInterval(sampleTimer);
  sampleTimer = setInterval(() => {
    if (cursor >= program.length) {
      clearInterval(sampleTimer);
      sampleTimer = null;
      finishGeneration('샘플 프리셋을 그대로 재생했어요. 문안은 krds-lint 로 다시 검사했어요.');
      return;
    }
    const step = 4 + Math.floor(Math.random() * 9);
    appendChunk(program.slice(cursor, cursor + step));
    cursor += step;
  }, 16);
}

function finishGeneration(message) {
  flushChunks();
  state.isStreaming = false;
  state.phase = 'done';
  ui.stop.disabled = true;
  ui.generate.disabled = false;
  for (const button of ui.presetList.querySelectorAll('button')) button.disabled = false;
  renderTree();
  setStatus(message, 'ok');
  // 파싱 결과는 React 렌더 패스에서 콜백으로 오므로 한 프레임 뒤에 읽는다.
  requestAnimationFrame(() => {
    if (state.phase !== 'done') return;
    updateLangMeta();
    refreshGeneratedLint();
  });
}

function refreshGeneratedLint() {
  const root = state.parseResult && state.parseResult.root;
  if (!root) {
    ui.outputLint.textContent = '';
    return;
  }
  const copy = extractCopyFromNodes(root);
  if (!copy.length) {
    ui.outputLint.textContent = '';
    return;
  }
  const joined = copy.join(' ');
  state.generatedLint = lintCopy(joined);
  renderLintReport(ui.outputLint, state.generatedLint, { apply: false, max: 6 });
}

function stopStreaming() {
  if (streamAbort) {
    try { streamAbort.abort(); } catch { /* 이미 끝났다 */ }
    streamAbort = null;
  }
  if (sampleTimer) {
    clearInterval(sampleTimer);
    sampleTimer = null;
  }
  if (state.isStreaming) {
    flushChunks();
    state.isStreaming = false;
    state.phase = 'idle';
    ui.stop.disabled = true;
    ui.generate.disabled = false;
    for (const button of ui.presetList.querySelectorAll('button')) button.disabled = false;
    renderTree();
    setStatus('생성을 멈췄어요. 지금까지 받은 화면은 그대로 볼 수 있어요.', 'warn');
  }
}

// ─────────────────────────────────────────────────────────────────────────────
// 액션 · 모드
// ─────────────────────────────────────────────────────────────────────────────

function handleAction(event) {
  if (!event) return;
  const params = event.params || {};
  // @ToAssistant 는 메시지를 humanFriendlyMessage 로 보낸다 (params 엔 context 만).
  const message = event.humanFriendlyMessage || params.message;

  if (event.type === 'continue_conversation') {
    showToast(message
      ? '@ToAssistant 액션: "' + message + '"'
      : '@ToAssistant 액션을 받았어요.');
    return;
  }
  if (event.type === 'open_url' && params.url) {
    showToast('@OpenUrl 액션: ' + params.url);
    return;
  }
  showToast('액션: ' + (event.type || '알 수 없음'));
}

function updateModeChip() {
  const label = {
    checking: '연결 확인 중',
    api: '실시간 생성',
    sample: '샘플 모드',
    unavailable: '샘플 모드',
  }[state.mode] || '샘플 모드';

  ui.modeChip.textContent = label;
  ui.modeChip.dataset.mode = state.mode;

  if (state.mode === 'api') {
    ui.modeNote.textContent = '/api/openui-demo 로 모델이 만든 OpenUI Lang 을 스트리밍해요.';
  } else if (state.mode === 'sample') {
    ui.modeNote.textContent = state.modeReason
      ? '실시간 생성 대신 샘플 프리셋을 재생해요. (' + state.modeReason + ')'
      : '샘플 프리셋을 재생해요. 파싱과 렌더링, krds-lint 검사는 실제로 돌아가요.';
  } else {
    ui.modeNote.textContent = state.modeReason
      ? '이 배포에서는 실시간 생성을 쓸 수 없어 샘플 프리셋으로 체험해요. (' + state.modeReason + ')'
      : '이 배포에서는 실시간 생성을 쓸 수 없어 샘플 프리셋으로 체험해요.';
  }
}

async function probeApi() {
  try {
    const response = await fetch(ENDPOINT, { method: 'GET', headers: { Accept: 'application/json' } });
    if (!response.ok) {
      state.mode = 'unavailable';
      state.modeReason = response.status === 404
        ? '정적 배포에는 이 엔드포인트가 없어요'
        : 'API 응답 ' + response.status;
      return;
    }
    const body = await response.json();
    if (body && body.configured) {
      state.mode = 'api';
      state.modeReason = '';
    } else {
      state.mode = 'sample';
      state.modeReason = (body && body.reason) || 'ANTHROPIC_API_KEY 가 설정되지 않았어요';
    }
  } catch {
    state.mode = 'unavailable';
    state.modeReason = 'API 에 연결하지 못했어요';
  } finally {
    updateModeChip();
  }
}

// ─────────────────────────────────────────────────────────────────────────────
// 초기화
// ─────────────────────────────────────────────────────────────────────────────

function updatePresetSelection() {
  for (const button of ui.presetList.querySelectorAll('button')) {
    button.setAttribute('aria-pressed', button.dataset.sampleId === state.sampleId ? 'true' : 'false');
  }
}

function buildPresets() {
  for (const sample of KRDS_SAMPLES) {
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'preset';
    button.dataset.sampleId = sample.id;

    const title = document.createElement('span');
    title.className = 'preset__title';
    title.textContent = sample.label;

    const hint = document.createElement('span');
    hint.className = 'preset__hint';
    hint.textContent = sample.hint;

    button.append(title, hint);
    button.addEventListener('click', () => {
      state.sampleId = sample.id;
      updatePresetSelection();
      runSample(sample);
    });
    ui.presetList.append(button);
  }
  updatePresetSelection();
}

function bindEvents() {
  ui.input.addEventListener('input', () => {
    const value = ui.input.value;
    state.input = value.slice(0, MAX_INPUT);
    if (value.length > MAX_INPUT) ui.input.value = state.input;
    updateCounter();
    scheduleInputLint();
  });

  ui.generate.addEventListener('click', () => { generate(); });
  ui.stop.addEventListener('click', stopStreaming);

  ui.copyLang.addEventListener('click', async () => {
    await copyText(state.response, ui.copyLang, 'OpenUI Lang 을 복사했어요.');
  });
  ui.copyPrompt.addEventListener('click', async () => {
    await copyText(ui.promptView.textContent, ui.copyPrompt, '시스템 프롬프트를 복사했어요.');
  });
}

async function copyText(text, button, message) {
  if (!text) {
    showToast('복사할 내용이 아직 없어요.');
    return;
  }
  try {
    await navigator.clipboard.writeText(text);
    showToast(message);
  } catch {
    showToast('브라우저가 클립보드 복사를 막았어요. 직접 선택해 주세요.');
    button.focus();
  }
}

function init() {
  buildPresets();
  bindEvents();

  ui.promptView.textContent = buildKrdsSystemPrompt();
  $('componentList').textContent = KRDS_COMPONENT_NAMES.join(' · ');
  $('libraryId').textContent = KRDS_LIBRARY_ID;

  setInput(DEFAULT_SAMPLE.source);
  refreshInputLint();
  reactRoot = createRoot(ui.renderHost);
  renderTree();
  updateLangMeta();
  updateModeChip();

  setStatus('프리셋을 누르면 바로 시작해요. 내 문구로 만들려면 아래 "화면 만들기"를 누르세요.', 'neutral');
  probeApi().then(() => {
    if (state.mode === 'api') {
      setStatus('모델 연결을 확인했어요. "화면 만들기"를 누르면 실시간으로 생성해요.', 'ok');
    }
  });
}

init();
