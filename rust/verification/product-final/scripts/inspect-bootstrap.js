JSON.stringify({
  href: location.href,
  scripts: [...document.scripts].map(s => ({ src: s.src, type: s.type })),
  legacy: { linter: typeof window.KRDSLint, markdown: typeof window.markdownit, sanitizer: typeof window.DOMPurify },
  csp: document.querySelector('meta[http-equiv="Content-Security-Policy"]')?.content,
  resources: performance.getEntriesByType('resource').map(r => ({ url: r.name, type: r.initiatorType })),
  theme: document.documentElement.getAttribute('data-theme'),
  mode: document.getElementById('generator-mode')?.value,
});
