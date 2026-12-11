// Browser test adapters only. Final packages contain none of this file.
const nativeFetch = window.fetch.bind(window);
const nativeTimeout = window.setTimeout.bind(window);
const nativeAnchorClick = HTMLAnchorElement.prototype.click;
const NativeFileReader = window.FileReader;
let pending = [], requests = [], copies = [], confirmations = [], downloads = [], revoked = [];
let copyFailures = false, downloadFailure = false, confirmAnswer = true, fastTimeout = false;
let clipboardAvailable = true, asyncCopyFailure = false, legacyCopyFailure = false;
let fileReadFailure = false, fileReads = 0;
let serial = 0, blobs = new Map(), installed = false;

export function sleep(ms) { return new Promise((resolve) => nativeTimeout(resolve, ms)); }
export function resetMocks() {
  if (!installed) {
    installed = true;
    window.fetch = async function(url, options) {
      if (!String(url).endsWith('/api/generate')) return nativeFetch(url, options);
      const spec = pending.shift();
      const record = { url: String(url), method: options.method, body: JSON.parse(options.body), aborted: false };
      requests.push(record);
      if (!spec) throw new Error('Unmocked paid API request');
      let controller;
      return new Promise((resolve, reject) => {
        let aborted = false;
        if (options.signal) options.signal.addEventListener('abort', () => {
          record.aborted = true;
          if (spec.ignoreAbort) return;
          aborted = true;
          const error = new DOMException('Aborted', 'AbortError');
          if (controller) { try { controller.error(error); } catch (_) {} }
          reject(error);
        }, { once: true });
        nativeTimeout(() => {
          if (aborted) return;
          if (spec.error) { reject(new TypeError(spec.error)); return; }
          const bytes = new TextEncoder().encode(spec.raw || '');
          let chunks = [];
          const chunkSize = spec.byteChunkSize || bytes.length || 1;
          for (let start = 0; start < bytes.length; start += chunkSize) chunks.push(bytes.slice(start, start + chunkSize));
          const stream = new ReadableStream({
            start(c) {
              controller = c;
              nativeTimeout(() => {
                if (aborted) return;
                for (const chunk of chunks) c.enqueue(chunk);
                if (spec.readError) c.error(new Error(spec.readError));
                else c.close();
              }, spec.streamDelay || 0);
            }
          });
          const response = new Response(spec.noBody ? null : stream, { status: spec.status || 200, headers: { 'Content-Type': 'text/event-stream' } });
          if (spec.noReader) Object.defineProperty(response, 'body', { value: {} });
          resolve(response);
        }, spec.delay || 0);
      });
    };
    document.execCommand = function(command, _ui, text) {
      if (command === 'copy') { copies.push(document.activeElement.value); return !(copyFailures || legacyCopyFailure); }
      if (command === 'insertText') {
        const area = document.activeElement;
        area.setRangeText(String(text), area.selectionStart, area.selectionEnd, 'end');
        area.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText', data: text }));
        return true;
      }
      return false;
    };
    window.confirm = function(text) { confirmations.push(String(text)); return confirmAnswer; };
    URL.createObjectURL = function(blob) {
      if (downloadFailure) throw new Error('Blob creation denied');
      const url = 'blob:product-test-' + (++serial);
      blobs.set(url, blob);
      return url;
    };
    URL.revokeObjectURL = function(url) { revoked.push(url); };
    HTMLAnchorElement.prototype.click = function() {
      if (!this.download) return nativeAnchorClick.call(this);
      const blob = blobs.get(this.href);
      const record = { filename: this.download, type: blob ? blob.type : '', text: '', firstBytes: [], url: this.href };
      downloads.push(record);
      if (blob) blob.text().then((text) => record.text = text);
      if (blob) blob.arrayBuffer().then((bytes) => record.firstBytes = [...new Uint8Array(bytes).slice(0, 3)]);
    };
    window.setTimeout = function(callback, delay, ...args) { return nativeTimeout(callback, fastTimeout && delay === 15000 ? 30 : delay, ...args); };
    window.FileReader = class extends NativeFileReader {
      readAsText(file, ...args) {
        fileReads++;
        if (fileReadFailure) { this.dispatchEvent(new Event('error')); return; }
        return super.readAsText(file, ...args);
      }
    };
  }
  pending = []; requests = []; copies = []; confirmations = []; downloads = []; revoked = [];
  copyFailures = false; downloadFailure = false; confirmAnswer = true; fastTimeout = false; blobs = new Map();
  clipboardAvailable = true; asyncCopyFailure = false; legacyCopyFailure = false;
  configureClipboard();
  fileReadFailure = false; fileReads = 0;
  delete window.KRDSBasePath;
}
export function queueResponse(spec) { pending.push(spec); }
export function setMockFlags(spec) {
  copyFailures = !!spec.copyFailures; downloadFailure = !!spec.downloadFailure;
  clipboardAvailable = spec.clipboardAvailable !== false;
  asyncCopyFailure = !!spec.asyncCopyFailure; legacyCopyFailure = !!spec.legacyCopyFailure;
  configureClipboard();
  confirmAnswer = spec.confirmAnswer !== false; fastTimeout = !!spec.fastTimeout;
  fileReadFailure = !!spec.fileReadFailure;
}
function configureClipboard() {
  Object.defineProperty(navigator, 'clipboard', { configurable: true, value: clipboardAvailable ? {
    writeText(text) { if (copyFailures || asyncCopyFailure) return Promise.reject(new Error('Clipboard denied')); copies.push(String(text)); return Promise.resolve(); }
  } : undefined });
}
export function stateJson() { return JSON.stringify({ requests, copies, confirmations, downloads, revoked, fileReads, temporaryTextareas: document.querySelectorAll('textarea[style*="opacity"]').length }); }
export function setApiRoot(root) { window.KRDSBasePath = { siteRootPath: root, buildSitePath(path) { return root + path; } }; }
export function fileInput(selector, text, size) {
  const transfer = new DataTransfer();
  const file = new File([text], '기관😀.json', { type: 'application/json' });
  if (size >= 0) Object.defineProperty(file, 'size', { value: size });
  transfer.items.add(file);
  const input = document.querySelector(selector);
  input.files = transfer.files;
  input.dispatchEvent(new Event('change', { bubbles: true }));
}
function inject(win, source) { const script = win.document.createElement('script'); script.textContent = source; win.document.head.appendChild(script); script.remove(); }
let originalMarkdown, originalPurify;
export function renderOriginalMarkdown(text) {
  const source = window.__krdsReferenceSources;
  if (!originalMarkdown) {
    inject(window, source.markdown); inject(window, source.purify);
    originalMarkdown = window.markdownit({ html: false, breaks: true, linkify: false });
    originalPurify = window.DOMPurify;
  }
  return originalPurify.sanitize(originalMarkdown.render(text), { ALLOWED_TAGS: ['h1','h2','h3','h4','h5','h6','p','ul','ol','li','strong','em','code','pre','table','thead','tbody','tr','th','td','blockquote','br','hr'] });
}
export async function originalSnapshot(kind, spec) {
  const source = window.__krdsReferenceSources;
  const iframe = document.createElement('iframe');
  const html = source[kind + 'Html'].replace(/<script\b[^>]*>[\s\S]*?<\/script>/gi, '').replace(/<meta\b[^>]*http-equiv="Content-Security-Policy"[^>]*>/gi, '').replace(/<link\b[^>]*>/gi, '');
  const loaded = new Promise((resolve) => iframe.onload = resolve);
  iframe.srcdoc = html; document.body.appendChild(iframe); await loaded;
  const win = iframe.contentWindow;
  win.localStorage.removeItem('krds-lint-history');
  const copied = [];
  Object.defineProperty(win.navigator, 'clipboard', { configurable: true, value: spec.clipboardAvailable !== false ? {
    writeText(text) { if (spec.copyFailures || spec.asyncCopyFailure) return Promise.reject(new Error('Clipboard denied')); copied.push(String(text)); return Promise.resolve(); }
  } : undefined });
  win.document.execCommand = command => {
    if (command !== 'copy') return false;
    copied.push(win.document.activeElement.value);
    return !(spec.copyFailures || spec.legacyCopyFailure);
  };
  win.confirm = () => spec.confirmAnswer !== false;
  const get = (id) => win.document.getElementById(id);
  const put = (id, value, event) => { get(id).value = value; if (event) get(id).dispatchEvent(new win.Event(event, { bubbles: true })); };
  inject(win, source.jargon); inject(win, source.engine); inject(win, source.schema); inject(win, source.validator);
  if (kind === 'generator') {
    inject(win, source.markdown); inject(win, source.purify); inject(win, source.generator);
    put('agency-name', spec.agency || '서울😀시', 'input'); put('agency-type', '지방자치단체', 'change');
    put('sample-1', '귀하의 신청이 반려되었습니다.', 'input');
    if (spec.mode) put('generator-mode', spec.mode, 'change');
    if (spec.raw !== undefined) {
      win.fetch = () => Promise.resolve(new win.Response(new win.ReadableStream({ start(c) { c.enqueue(new win.TextEncoder().encode(spec.raw)); c.close(); } }), { status: spec.status || 200 }));
      get('generator-form').dispatchEvent(new win.Event('submit', { bubbles: true, cancelable: true }));
      await sleep(120);
    } else if (spec.fallback) { get('fallback-btn').click(); }
    if (spec.copy) { get('copy-md-btn').click(); await sleep(20); }
    const snapshot = { output: get('output-content').innerHTML, title: get('output-title').textContent, gates: get('quality-gates').innerHTML, issues: get('quality-issues-list').innerHTML, score: get('quality-score').textContent, busy: get('stream-output').getAttribute('aria-busy'), error: get('generating-error').textContent, copyLabel: get('copy-md-btn').textContent, copied, temporaryTextareas: win.document.querySelectorAll('textarea[style*="opacity"]').length };
    iframe.remove(); return snapshot;
  }
  if (kind === 'lint') {
    inject(win, source.lint);
    for (const [key, enabled] of Object.entries(spec.options || {})) {
      const chip = win.document.querySelector(`.opt-chip[data-opt="${key}"]`);
      if ((chip.getAttribute('aria-checked') === 'true') !== enabled) chip.click();
    }
    put('inputText', spec.text, 'input'); get('lintBtn').click();
    if (spec.rulepack) { put('rulepackInput', spec.rulepack); get('rulepackApplyBtn').click(); }
    if (spec.filter) win.document.querySelector(`.filter-tab[data-filter="${spec.filter}"]`).click();
    if (spec.copy) { get('copyBtn').click(); await sleep(20); }
    if (spec.share) { get('shareLinkBtn').click(); await sleep(20); }
    const snapshot = { highlight: get('highlightedText').innerHTML, issues: get('issuesList').innerHTML, improved: get('improvedText').textContent, title: get('issuesTitle').textContent, score: get('scoreSection').innerHTML, status: get('rulepackStatus').innerHTML, copyLabel: get('copyBtn').textContent, copied, shareDisabled: get('shareLinkBtn').disabled, shareTitle: get('shareLinkBtn').title, temporaryTextareas: win.document.querySelectorAll('textarea[style*="opacity"]').length };
    iframe.remove(); return snapshot;
  }
  if (kind === 'offline') {
    inject(win, source.offline); put('input-text', spec.text); get('lint-btn').click();
    if (spec.rulepack) { put('rulepack-input', spec.rulepack); get('rulepack-apply-btn').click(); }
    const snapshot = { result: get('result-panel').innerHTML, status: get('rulepack-status').innerHTML };
    iframe.remove(); return snapshot;
  }
  iframe.remove(); throw new Error('Unknown reference UI');
}
