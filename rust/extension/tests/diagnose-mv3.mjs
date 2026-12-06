// Local Chromium MV3 qualification only. Never shipped in the extension.
import { chromium } from '/Users/7457948/.claude/skills/gstack/node_modules/playwright/index.mjs';
import { resolve } from 'node:path';
import { mkdir, writeFile } from 'node:fs/promises';

const extension = resolve('rust/extension/dist');
const evidence = resolve('rust/extension/evidence');
await mkdir(evidence, { recursive: true });
const context = await chromium.launchPersistentContext(resolve(evidence, 'mv3-profile'), {
  headless: false,
  args: ['--headless=new', `--disable-extensions-except=${extension}`, `--load-extension=${extension}`],
  viewport: { width: 1280, height: 900 },
});
const page = await context.newPage();
const errors = [];
const requests = [];
page.on('pageerror', error => errors.push(String(error)));
page.on('console', message => { if (['error', 'warning'].includes(message.type())) errors.push(message.text()); });
page.on('request', request => requests.push(request.url()));
const session = await context.newCDPSession(page);
const worlds = [];
session.on('Runtime.executionContextCreated', ({ context }) => worlds.push(context));
await session.send('Runtime.enable');
try {
  await page.goto('http://127.0.0.1:8300/lint.html');
  await page.waitForTimeout(1000);
  const worldResults = [];
  for (const world of worlds) {
    try {
      const value = await session.send('Runtime.evaluate', {
        contextId: world.id,
        expression: 'JSON.stringify({url:location.href,ready:document.readyState,textarea:document.querySelector("#inputText") instanceof HTMLTextAreaElement,element:document.querySelector("#inputText") instanceof Element,window:window instanceof Window,backdrops:document.querySelectorAll(".krds-inline-lint-backdrop").length})',
        returnByValue: true,
      });
      worldResults.push({ name: world.name, origin: world.origin, result: value.result, exception: value.exceptionDetails });
    } catch (error) { worldResults.push({ name: world.name, error: String(error) }); }
  }
  const result = { errors, requests, worldResults };
  await writeFile(resolve(evidence, 'mv3-diagnosis.json'), JSON.stringify(result, null, 2));
  console.log(JSON.stringify(result, null, 2));
} finally { await context.close(); }
