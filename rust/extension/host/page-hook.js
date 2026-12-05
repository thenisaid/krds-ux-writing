// Web API setter adapter. No linting, selection, or replacement logic.
(function () {
  function installValueHook() {
    if (window.__krdsValueHookInstalled) return;
    window.__krdsValueHookInstalled = true;
    const proto = window.HTMLTextAreaElement.prototype;
    const descriptor = Object.getOwnPropertyDescriptor(proto, 'value');
    if (!descriptor || !descriptor.set || !descriptor.get) return;
    Object.defineProperty(proto, 'value', {
      configurable: true,
      enumerable: descriptor.enumerable,
      get: descriptor.get,
      set(value) {
        descriptor.set.call(this, value);
        this.dispatchEvent(new CustomEvent('krds:value-changed', { bubbles: true }));
      }
    });
  }
  window.__krdsInstallValueHook = installValueHook;
  installValueHook();
})();
