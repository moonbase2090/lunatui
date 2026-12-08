#!/usr/bin/env node
// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT
//
// Verifies the live Lunatui WASM playground PoC in headless Chromium against
// the shipped site/assets/sandbox/lunatui_web_bg.wasm bundle.

import http from 'node:http';
import { readFileSync } from 'node:fs';
import { dirname, extname, join, resolve } from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '..', '..');
const siteDir = join(root, 'site');
const pocHtml = join(here, 'playground-poc.html');

const require = createRequire(join(siteDir, 'package.json'));
const { chromium } = require('playwright');

const MIME = {
  '.html': 'text/html',
  '.js': 'application/javascript',
  '.css': 'text/css',
  '.wasm': 'application/wasm',
};

const routes = new Map([
  ['/', pocHtml],
  ...['xterm.css', 'xterm.js', 'lunatui_web.js', 'lunatui_web_bg.wasm'].map((name) => {
    const route = `/assets/sandbox/${name}`;
    return [route, join(siteDir, route)];
  }),
]);

const server = http.createServer((req, res) => {
  const urlPath = (req.url || '/').split('?')[0];
  const filePath = routes.get(urlPath);
  if (!filePath) {
    res.writeHead(404);
    res.end('not found');
    return;
  }
  res.writeHead(200, { 'Content-Type': MIME[extname(filePath)] || 'application/octet-stream' });
  res.end(readFileSync(filePath));
});

await new Promise((r) => server.listen(0, '127.0.0.1', r));
const { port } = server.address();
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1200, height: 760 } });
const errors = [];
page.on('pageerror', (e) => errors.push(String(e)));

const readState = async () => {
  await page.waitForTimeout(80);
  return page.evaluate(() => ({
    metrics: window.__pocMetrics,
    status: document.getElementById('status').textContent,
    snippet: document.getElementById('snippet').textContent,
    text: document.querySelector('.xterm-rows')?.innerText?.trim() || '',
  }));
};

await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });
await page.waitForFunction(() => window.__pocMetrics && window.__pocMetrics.framesRendered >= 1);
const initial = await readState();

await page.click('#btn-down');
await page.waitForFunction(() => window.__pocMetrics.framesRendered >= 2);
const afterDown = await readState();

await page.locator('#cols').evaluate((el) => {
  el.value = '56';
  el.dispatchEvent(new Event('input'));
});
await page.waitForFunction(() => window.__pocMetrics.cols === 56);
const afterResize = await readState();

await page.selectOption('#template', 'form');
await page.waitForFunction(() => window.__pocMetrics.template === 'form');
const afterSwitch = await readState();

const unlistedStatus = (await page.request.get(`http://127.0.0.1:${port}/package.json`)).status();
await browser.close();
server.close();

const checks = [
  ['unlisted site file returns 404', unlistedStatus === 404],
  ['zero page errors', errors.length === 0],
  ['initial list renders Gauge selected', initial.text.includes('> Gauge')],
  ['Down moves selection to Table', afterDown.text.includes('> Table')],
  ['Resize 56 preserves Table selection', afterResize.text.includes('> Table')],
  ['Resize updates synced Rust snippet', afterResize.snippet.includes('Session::new("list", 56, 20)')],
  ['Switch to form renders Ada', afterSwitch.text.includes('Ada')],
  ['Switch updates synced Rust snippet', afterSwitch.snippet.includes('Session::new("form", 56, 20)')],
];

console.log('=== Lunatui WASM Playground PoC Verification ===');
console.log('Initial (list 80x20):', JSON.stringify(initial.metrics));
console.log('After Down:', JSON.stringify(afterDown.metrics));
console.log('After Resize (56x20):', JSON.stringify(afterResize.metrics));
console.log('After Switch (form 56x20):', JSON.stringify(afterSwitch.metrics));
for (const [label, ok] of checks) {
  console.log(`${ok ? 'PASS' : 'FAIL'}: ${label}`);
}

if (checks.some(([, ok]) => !ok)) {
  process.exit(1);
}
