// Reference-only Electron process probe; never included in a Rust product.
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');
const { app, BrowserWindow, session } = require('electron');
const root = path.resolve(__dirname, '../../..');
const original = path.join(root, 'offline-app/electron/main.js');
const data = path.join(root, 'rust/build/electron-geometry-user-data');
fs.mkdirSync(data, { recursive: true });
app.setPath('userData', data);
app.whenReady().then(() => {
  session.defaultSession.webRequest.onBeforeRequest({ urls: ['http://*/*', 'https://*/*'] },
    (_request, callback) => callback({ cancel: true }));
});
app.on('browser-window-created', (_event, window) => {
  window.webContents.once('did-finish-load', async () => {
    try {
      const viewport = await window.webContents.executeJavaScript('({width:innerWidth,height:innerHeight,title:document.title,node:typeof process,require:typeof require})');
      const result = {
        schema: 'krds/original-electron-window@1',
        platform: process.platform, architecture: process.arch,
        electron: process.versions.electron,
        source_sha256: crypto.createHash('sha256').update(fs.readFileSync(original)).digest('hex'),
        html_sha256: crypto.createHash('sha256').update(fs.readFileSync(path.join(root, 'offline-app/index.html'))).digest('hex'),
        outer: window.getBounds(), content: window.getContentBounds(), minimum: window.getMinimumSize(),
        title: window.getTitle(), windows: BrowserWindow.getAllWindows().length, viewport,
      };
      console.log(JSON.stringify(result));
      app.exit(0);
    } catch (error) {
      console.error(error);
      app.exit(1);
    }
  });
});
setTimeout(() => { console.error('Original Electron window did not load within 20 seconds'); app.exit(1); }, 20000);
require(original);
