// Test-only original Playwright actions, using the installed gstack dependency.
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import {createRequire} from 'node:module';
import {python,referenceRoot} from './common.js';
const require = createRequire('/Users/7457948/.claude/skills/gstack/package.json');
const {chromium} = require('playwright');
const extension = path.resolve(referenceRoot,'../../extension/dist');
const profile = fs.mkdtempSync(path.join(os.tmpdir(),'krds-ext-test-'));
const evidence = path.resolve(referenceRoot,'../evidence/chrome-playwright');
fs.mkdirSync(evidence,{recursive:true});
const results={};
const ctx=await chromium.launchPersistentContext(profile,{headless:false,args:[`--disable-extensions-except=${extension}`,`--load-extension=${extension}`]});
try {
  const page=ctx.pages()[0] || await ctx.newPage();
  await page.goto('http://127.0.0.1:8300/lint.html',{waitUntil:'networkidle'});
  fs.writeFileSync(path.join(evidence,'context-defaults.json'),JSON.stringify(await page.evaluate(() => ({
    language:navigator.language,languages:Array.from(navigator.languages),
    locale:new Intl.DateTimeFormat().resolvedOptions().locale,
    light:matchMedia('(prefers-color-scheme: light)').matches,
    dark:matchMedia('(prefers-color-scheme: dark)').matches,
    reducedMotion:matchMedia('(prefers-reduced-motion: reduce)').matches,
    forcedColors:matchMedia('(forced-colors: active)').matches,
    contrast:matchMedia('(prefers-contrast: more)').matches,
    viewport:{width:innerWidth,height:innerHeight},
    screen:{width:screen.width,height:screen.height},focused:document.hasFocus(),
  })),null,2));
  await page.waitForTimeout(500);
  results.backdrop_present_before_sample=await page.locator('.krds-inline-lint-backdrop').count()>0;
  await page.getByRole('button',{name:'샘플 텍스트 불러오기'}).click();
  await page.waitForTimeout(800);
  results.live_region_after_sample=await page.locator('.sr-only').innerText();
  results.mark_count_after_sample=await page.locator('mark.krds-inline-lint-mark').count();
  const first=page.locator('mark.krds-inline-lint-mark').first();
  if(await first.count()>0) {
    await first.click();await page.waitForTimeout(300);
    const popover=page.locator('.krds-inline-lint-popover');
    results.popover_visible_after_click=await popover.isVisible();
    results.popover_text=results.popover_visible_after_click?await popover.innerText():null;
  } else {results.popover_visible_after_click=false;}
  await page.screenshot({path:path.join(evidence,'headed-playwright.jpg'),type:'jpeg',quality:75});
  fs.writeFileSync(path.join(evidence,'measurements.json'),JSON.stringify(results,null,2));
} finally {await ctx.close();}
// Execute the untouched original Python explicit checks, including Korean messages.
const checked=python('chrome-reference.py',results);
process.stdout.write(checked.stdout);process.stderr.write(checked.stderr);process.exitCode=checked.status;

