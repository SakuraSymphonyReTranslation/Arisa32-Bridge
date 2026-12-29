'use strict';

// Render the shipped frontend with sample native responses. No Google account,
// pairing code, game files or running Bridge session is used.
const assert = require('node:assert/strict');
const fs = require('node:fs/promises');
const http = require('node:http');
const os = require('node:os');
const path = require('node:path');
const {chromium} = require('playwright-core');

const source = path.resolve(__dirname, '../desktop-ui/src');
const output = process.argv[2] || path.join(os.tmpdir(), 'arisa32-bridge-doc-pictures');
const files = {
  'index.html': 'text/html', 'style.css': 'text/css',
  'app.js': 'text/javascript', 'updates.js': 'text/javascript',
  'theme.js': 'text/javascript', 'wordmark.svg': 'image/svg+xml',
};
const games = [
  {profile: 'dc2pc', name: 'D.C. II Plus Communication', data: 'C:/Games/DC2PC/AdvData', executable: 'DC2PC.exe'},
  {profile: 'dc4ph', name: 'D.C. 4 Plus Harmony', data: 'C:/Games/DC4PH/AdvData', executable: 'DC4PHDL.exe'},
];

async function main() {
  await fs.mkdir(output, {recursive: true});
  const server = http.createServer(async (request, response) => {
    const file = request.url === '/' ? 'index.html' : request.url.slice(1);
    if (!files[file]) return response.writeHead(404).end();
    try {
      response.writeHead(200, {'Content-Type': files[file] + '; charset=utf-8'});
      response.end(await fs.readFile(path.join(source, file)));
    } catch { response.writeHead(500).end(); }
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  const browser = await chromium.launch({channel: 'msedge', headless: true});
  const results = [];
  try {
    for (const language of ['id', 'en']) {
      for (const scene of ['setup', 'connected', 'manage', 'updates']) {
        const theme = scene === 'manage' || scene === 'updates' ? 'dark' : 'light';
        const context = await browser.newContext({viewport: {width: 1000, height: scene === 'updates' ? 980 : 760}, deviceScaleFactor: 1, colorScheme: theme});
        await context.addInitScript(({games, language, theme, scene}) => {
          localStorage.setItem('language', language);
          localStorage.setItem('theme', theme);
          const config = {pc: null, phone: null, desktop_json: '', games: scene === 'manage' ? games : games.slice(0, 1)};
          const update = {automatic: true, current: '0.1.0', phase: 'idle', version: null, downloaded: 0, total: null};
          window.__TAURI__ = {
            event: {listen: async () => {}},
            core: {invoke: async (command, args) => {
              switch (command) {
                case 'set_theme': return;
                case 'update_status': return structuredClone(update);
                case 'check_update': update.phase = 'current'; return;
                case 'set_automatic_updates': update.automatic = args.automatic; return;
                case 'platform': return [true, false];
                case 'profiles': return games.map(game => [game.profile, game.name]);
                case 'load_config': return structuredClone(config);
                case 'lan_networks': return [{pc: '192.168.1.10', name: 'Ethernet'}];
                case 'bridge_status': return scene === 'manage' || scene === 'connected'
                  ? [{phase: 'running'}, {state: 'connected', game: scene === 'manage' ? 0 : null, title: games[0].name, in_use: scene === 'manage' ? games[0] : null, preparing: false}]
                  : [{phase: 'stopped'}, null];
                default: throw new Error('Unexpected documentation action ' + command);
              }
            }},
          };
        }, {games, language, theme, scene});
        const page = await context.newPage();
        const errors = [];
        page.on('pageerror', error => errors.push(String(error)));
        await page.goto('http://127.0.0.1:' + server.address().port);
        await page.locator('#checkUpdate:not(:disabled)').waitFor({state: 'attached'});
        await page.waitForFunction(() => !document.querySelector('#editor').disabled || !document.querySelector('#manage').disabled);
        await page.waitForFunction(() => document.querySelectorAll('#games li').length > 0);
        if (scene === 'connected') {
          await page.waitForFunction(() => document.querySelector('#help').textContent.includes('Remote Play'));
        }
        if (scene === 'manage') {
          await page.locator('#manage').click();
          assert.equal(await page.locator('#games li').first().locator('.remove').isDisabled(), true);
          assert.equal(await page.locator('#games li').nth(1).locator('.remove').isEnabled(), true);
        }
        if (scene === 'updates') {
          await page.locator('#updates summary').click();
          await page.locator('#automaticUpdates').uncheck();
          assert.equal(await page.locator('#checkUpdate').isEnabled(), true);
          await page.locator('#updates').evaluate(node => node.scrollIntoView({block: 'end'}));
        }
        assert.equal(await page.locator('html').getAttribute('data-theme'), theme);
        assert.equal(await page.locator('html').getAttribute('lang'), language);
        assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);
        assert.deepEqual(errors, []);
        await page.locator('header h1').click();
        const name = scene + '-' + language + '.png';
        await page.screenshot({path: path.join(output, name)});
        results.push({name, language, theme, scene, errors});
        await context.close();
      }
    }
  } finally {
    await browser.close();
    await new Promise(resolve => server.close(resolve));
  }
  await fs.writeFile(path.join(output, 'capture-results.json'), JSON.stringify(results, null, 2) + '\n');
  console.log('Captured ' + results.length + ' documentation screenshots in ' + output);
}

main().catch(error => {console.error(error); process.exitCode = 1;});
