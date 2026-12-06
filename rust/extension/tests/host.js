// Test-only native browser adapters.
let tabs = [];
export function setup() {
  tabs = [];
  window.chrome = { tabs: { create(options) { tabs.push(options.url); return Promise.resolve(options); } } };
}
export function tabUrls() { return JSON.stringify(tabs); }
export function sleep(ms) { return new Promise(resolve => setTimeout(resolve, ms)); }
export function installPageHook() {
  const script = document.createElement('script');
  script.textContent = window.__krdsPageHookSource;
  document.head.appendChild(script); script.remove();
}
export function preparePageHook(source) { window.__krdsPageHookSource = source; }
