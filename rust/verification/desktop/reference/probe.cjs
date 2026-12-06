// Characterization only: observe the unchanged original main process.
const path = require('node:path');
const fs = require('node:fs');
const { app, BrowserWindow } = require('electron');
const original = path.resolve(process.argv[2]);
const output = path.resolve(process.argv[3]);
const profile = path.join(path.dirname(output), 'original-owned-profile');
fs.mkdirSync(profile, { recursive: true });
app.setPath('userData', profile);
app.commandLine.appendSwitch('disable-background-networking');
app.commandLine.appendSwitch('disable-component-update');
app.commandLine.appendSwitch('disable-domain-reliability');
const records = [];
let completed = false;
app.on('browser-window-created', (_event, win) => {
  win.webContents.once('did-finish-load', async () => {
    if (completed) return;
    const state = label => ({ label, bounds: win.getBounds(), content: win.getContentBounds(), minimum: win.getMinimumSize(), title: win.getTitle() });
    records.push(state('initial'));
    win.setBounds({ width: 400, height: 300 });
    await new Promise(resolve => setTimeout(resolve, 150));
    records.push(state('minimum'));
    win.setBounds({ width: 1000, height: 760 });
    await new Promise(resolve => setTimeout(resolve, 150));
    records.push(state('restored'));
    const web = await win.webContents.executeJavaScript('JSON.stringify({title:document.title,require:typeof window.require,ipc:typeof window.ipcRenderer,csp:document.querySelector("meta[http-equiv=\"Content-Security-Policy\"]").content,scripts:[...document.scripts].map(s=>s.getAttribute("src"))})');
    completed = true;
    fs.writeFileSync(output, JSON.stringify({ electron: process.versions.electron, platform: process.platform, records, web: JSON.parse(web) }, null, 2) + '\n');
    app.quit();
  });
});
setTimeout(() => { if (!completed) { console.error('Original desktop probe timed out'); app.exit(1); } }, 15000).unref();
require(original);
