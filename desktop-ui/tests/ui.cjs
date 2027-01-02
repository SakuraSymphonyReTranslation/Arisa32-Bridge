'use strict';

const assert = require('node:assert/strict');
const fs = require('node:fs/promises');
const http = require('node:http');
const os = require('node:os');
const path = require('node:path');
const {chromium} = require('playwright-core');

const source = path.resolve(__dirname, '../src');
const output = process.env.ARISA32_UI_TEST_OUTPUT || path.join(os.tmpdir(), 'arisa32-bridge-ui-tests');
const fixture = [
  {profile: 'dcsv', name: 'D.C. Summer Vacation', data: 'C:/test-fixtures/DCSV/AdvData', executable: 'DCSV.exe'},
  {profile: 'dc4ph', name: 'D.C. 4 Plus Harmony', data: 'C:/test-fixtures/DC4PH/AdvData', executable: 'DC4PHDL.exe'},
];
const types = {'.html': 'text/html', '.css': 'text/css', '.js': 'text/javascript', '.svg': 'image/svg+xml'};

async function main() {
  await fs.mkdir(output, {recursive: true});
  const server = http.createServer(async (request, response) => {
    try {
      const file = request.url === '/' ? 'index.html' : request.url.slice(1);
      if (file === 'login') {
        const template = await fs.readFile(path.join(source, '../../src/login.html'), 'utf8');
        const brand = await fs.readFile(path.join(source, 'wordmark.svg'), 'utf8');
        const html = template.replace('{brand}', brand).replaceAll('{title}', 'Berhasil masuk di PC')
          .replace('{hint}', 'Tutup tab ini dan kembali ke Arisa32 Bridge.')
          .replace('{english_title}', 'Signed in on this PC')
          .replace('{english_hint}', 'Close this tab and return to Arisa32 Bridge.').replace('{kind}', 'ok');
        response.writeHead(200, {'Content-Type': 'text/html; charset=utf-8'}).end(html);
      } else if (['index.html', 'app.js', 'updates.js', 'theme.js', 'style.css', 'wordmark.svg'].includes(file)) {
        response.writeHead(200, {'Content-Type': types[path.extname(file)] + '; charset=utf-8'}).end(await fs.readFile(path.join(source, file)));
      } else response.writeHead(404).end();
    } catch (error) { response.writeHead(500).end(String(error)); }
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  const base = 'http://127.0.0.1:' + server.address().port;
  const browser = await chromium.launch({channel: process.env.PLAYWRIGHT_CHANNEL || 'msedge', headless: true});
  const checks = [];
  try {
    const context = await browser.newContext({viewport: {width: 850, height: 670}, colorScheme: 'light'});
    await context.addInitScript(games => {
      const override = localStorage.getItem('test-games');
      if (override) games = JSON.parse(override);
      window.test = {phase: override ? 'stopped' : 'running', active: override ? null : games[0], preparing: false, config: {pc: null, phone: null, desktop_json: '', games}, calls: [], listeners: {}};
      test.update = {automatic: localStorage.getItem('test-auto') !== 'off', current: '0.1.0', phase: 'idle', version: null, downloaded: 0, total: null};
      window.__TAURI__ = {
        event: {listen: async (name, handler) => {test.listeners[name] = handler;}},
        core: {invoke: async (name, args) => {
          test.calls.push({name, args});
          switch (name) {
            case 'set_theme': return;
            case 'update_status': return structuredClone(test.update);
            case 'set_automatic_updates':
              if (test.failUpdateSettings) throw 'update settings not saved';
              test.update.automatic = args.automatic;
              if (test.update.phase === 'settings_error') test.update.phase = 'idle';
              localStorage.setItem('test-auto', args.automatic ? 'on' : 'off'); return;
            case 'check_update':
              test.update.phase = test.nextUpdate || 'available';
              test.update.version = test.update.phase === 'available' ? '0.2.0' : null;
              test.listeners['update-changed']({payload: structuredClone(test.update)}); return;
            case 'install_update':
              if (test.phase !== 'stopped') throw 'update requires stopped Bridge';
              test.update.phase = 'downloading'; test.update.downloaded = 50; test.update.total = 100;
              test.listeners['update-changed']({payload: structuredClone(test.update)});
              await new Promise(resolve => {test.finishDownload = resolve;});
              test.update.phase = 'install_error';
              test.listeners['update-changed']({payload: structuredClone(test.update)}); return;
            case 'profiles': return [['dcsv', 'D.C. Summer Vacation'], ['dc4ph', 'D.C. 4 Plus Harmony']];
            case 'profile_policies': return [{id: 'dconsen', display_name: 'D.C. Onsen Hen', remote_play_policy: 'deny'}];
            case 'platform': return [true, false];
            case 'load_config': return structuredClone(test.config);
            case 'lan_networks': return [{pc: '192.168.100.4', name: 'Test network'}];
            case 'bridge_status': return [{phase: test.phase, detail: test.phase === 'starting' ? test.startup : test.loginError}, test.phase === 'running' ? {state: 'connected', game: test.active ? 0 : null, title: test.active?.name, in_use: test.active, preparing: test.preparing} : null];
            case 'update_games':
              if (test.startOnApply) {test.active = test.startOnApply; test.preparing = true; test.startOnApply = null;}
              if (test.active && !args.games.some(game => JSON.stringify(game) === JSON.stringify(test.active))) throw 'game in use';
              test.config.games = structuredClone(args.games); return;
            case 'save_config': test.config = structuredClone(args.config); return;
            case 'stop_bridge': test.phase = 'stopped'; return true;
            case 'start_bridge': test.phase = 'starting'; test.startup = {step: 'signing_in'}; return;
            case 'check_games': return ['Test fixture (dcsv) 8 assets'];
            case 'import_config': case 'pick_oauth': case 'pick_game': return null;
            case 'renew_code': case 'quit': return true;
            default: throw new Error('Unhandled test command ' + name);
          }
        }},
      };
    }, fixture);
    const page = await context.newPage();
    const errors = [];
    page.on('pageerror', error => errors.push(String(error)));
    page.setDefaultTimeout(5000);
    await page.goto(base);
    await page.locator('#manage:not(:disabled)').waitFor();
    await page.locator('#manage').click();
    assert.equal(await page.locator('#games li').count(), 2);
    assert.equal(await page.locator('#games li').nth(0).locator('.remove').isDisabled(), true);
    assert.equal(await page.locator('#games li').nth(0).locator('select').isDisabled(), true);
    assert.equal(await page.locator('#games li').nth(0).locator('.in-use').isVisible(), true);
    assert.equal(await page.locator('#games li').nth(1).locator('.remove').isEnabled(), true);
    await page.locator('#games li').nth(1).locator('.remove').click();
    await page.locator('#applyGames').click();
    await page.locator('#manage').waitFor({state: 'visible'});
    assert.equal(await page.evaluate(() => test.config.games.length), 1);
    checks.push('Active removal and profile controls disabled. Other game removed and applied.');

    await page.reload();
    await page.locator('#manage:not(:disabled)').waitFor();
    await page.locator('#manage').click();
    await page.locator('#games li').nth(1).locator('.remove').click();
    await page.evaluate(game => {test.startOnApply = game;}, fixture[1]);
    await page.locator('#applyGames').click();
    await page.locator('#games li').nth(1).locator('.in-use').waitFor({state: 'visible'});
    assert.equal(await page.locator('#games li').count(), 2);
    assert.equal(await page.locator('#games li').nth(1).locator('.remove').isDisabled(), true);
    assert.equal(await page.locator('#games li').nth(0).locator('.remove').isEnabled(), true);
    checks.push('Game starting during editing restored and protected after backend rejection.');

    await page.locator('#theme').selectOption('dark');
    assert.equal(await page.locator('html').getAttribute('data-theme'), 'dark');
    await page.screenshot({path: path.join(output, 'manage-dark-id.png'), fullPage: true});
    await page.locator('#language').selectOption('en');
    await page.locator('#theme').selectOption('light');
    assert.equal(await page.locator('html').getAttribute('lang'), 'en');
    await page.screenshot({path: path.join(output, 'manage-light-en.png'), fullPage: true});
    await page.reload();
    await page.locator('#manage:not(:disabled)').waitFor();
    assert.equal(await page.locator('#theme').inputValue(), 'light');
    assert.equal(await page.locator('#language').inputValue(), 'en');
    await page.locator('#theme').selectOption('system');
    await page.emulateMedia({colorScheme: 'dark'});
    await page.waitForFunction(() => document.documentElement.dataset.theme === 'dark');
    assert.equal(await page.locator('html').getAttribute('data-theme'), 'dark');
    await page.emulateMedia({colorScheme: 'light'});
    await page.waitForFunction(() => document.documentElement.dataset.theme === 'light');
    assert.equal(await page.locator('html').getAttribute('data-theme'), 'light');
    checks.push('Theme and language persist. System theme follows preference changes.');

    const contrasts = [];
    for (const theme of ['light', 'dark']) {
      await page.locator('#theme').selectOption(theme);
      for (const width of [470, 850, 1200]) {
        await page.setViewportSize({width, height: width === 470 ? 460 : 670});
        await page.locator('#manage').click();
        assert.deepEqual(await page.evaluate(() => ({body: document.documentElement.scrollWidth <= innerWidth, main: document.querySelector('main').scrollWidth <= document.querySelector('main').clientWidth})), {body: true, main: true});
        await page.locator('#cancelEdit').click();
      }
      const values = await page.evaluate(() => {
        const root = getComputedStyle(document.documentElement);
        const pairs = [['--ink', '--background'], ['--muted', '--background'], ['--accent', '--background'], ['--success', '--panel'], ['--error', '--panel'], ['--disabled-ink', '--disabled'], ['--button-ink', '--button']];
        const luminance = hex => {
          if (hex.length === 4) hex = '#' + [...hex.slice(1)].map(c => c + c).join('');
          const c = hex.replace('#', '').match(/../g).map(x => parseInt(x, 16) / 255).map(x => x <= .04045 ? x / 12.92 : ((x + .055) / 1.055) ** 2.4);
          return c[0] * .2126 + c[1] * .7152 + c[2] * .0722;
        };
        return pairs.map(([a, b]) => {
          const light = [luminance(root.getPropertyValue(a).trim()), luminance(root.getPropertyValue(b).trim())].sort((x, y) => y - x);
          return {pair: [a, b], ratio: (light[0] + .05) / (light[1] + .05)};
        });
      });
      for (const value of values) assert.ok(value.ratio >= 4.5, theme + ' ' + value.pair + ' contrast ' + value.ratio);
      contrasts.push({theme, values});
    }
    checks.push('Both themes fit 470, 850 and 1200 pixels. Seven text pairs per theme meet 4.5:1.');

    await page.setViewportSize({width: 850, height: 670});
    await page.locator('#manage').click();
    await page.evaluate(() => {test.active = null; test.preparing = false; test.listeners['bridge-changed']();});
    await page.locator('#games li').nth(0).locator('.remove:not(:disabled)').waitFor();
    await page.locator('#cancelEdit').click();
    await page.locator('#stop').click();
    await page.locator('#endSession[open]').waitFor();
    await page.keyboard.press('Escape');
    assert.equal(await page.locator('#endSession').isVisible(), false);
    await page.locator('#stop').click();
    await page.locator('[value="end"]').click();
    await page.locator('#start:not(:disabled)').waitFor();
    await page.locator('#advanced > summary').click();
    await page.locator('#check').click();
    await page.locator('#import').click();
    await page.locator('#developer > summary').click();
    await page.locator('#browse').click();
    await page.locator('#add').click();
    await page.locator('#save').click();
    await page.locator('#start').click();
    await page.locator('#stop').click();
    await page.locator('#start:not(:disabled)').waitFor();
    await page.locator('#quit').click();
    checks.push('Returning unlocks the game. Cancel, disconnect, setup, and file-picker cancellation work.');

    await page.locator('#updates > summary').click();
    await page.locator('#automaticUpdates').uncheck();
    await page.waitForFunction(() => !test.update.automatic);
    await page.reload();
    await page.locator('#manage:not(:disabled)').waitFor();
    await page.locator('#updates > summary').click();
    assert.equal(await page.locator('#automaticUpdates').isChecked(), false);
    await page.locator('#checkUpdate').click();
    await page.locator('#installUpdate').waitFor({state: 'visible'});
    assert.equal(await page.locator('#installUpdate').isDisabled(), true);
    assert.equal(await page.locator('#updateWait').isVisible(), true);
    assert.equal(await page.evaluate(() => test.calls.filter(call => call.name === 'install_update').length), 0);
    await page.locator('#stop').click();
    await page.locator('#endSession [value="end"]').click();
    await page.locator('#installUpdate:not(:disabled)').waitFor();
    await page.locator('#installUpdate').click();
    await page.keyboard.press('Escape');
    assert.equal(await page.evaluate(() => test.calls.filter(call => call.name === 'install_update').length), 0);
    await page.locator('#installUpdate').click();
    await page.locator('#confirmUpdate [value="install"]').click();
    await page.locator('#updateProgress').waitFor({state: 'visible'});
    assert.equal(await page.locator('#updateProgress').getAttribute('value'), '50');
    assert.equal(await page.locator('#start').isDisabled(), true);
    assert.equal(await page.locator('#quit').isDisabled(), true);
    await page.evaluate(() => {test.update.total = null; test.listeners['update-changed']({payload: structuredClone(test.update)});});
    assert.equal(await page.locator('#updateProgress').getAttribute('value'), null);
    assert.equal((await page.locator('#updateStatus').textContent()).includes('%'), false);
    await page.evaluate(() => {test.update.total = 100; test.listeners['update-changed']({payload: structuredClone(test.update)});});
    await page.evaluate(() => test.finishDownload());
    await page.waitForFunction(() => document.getElementById('updateStatus').classList.contains('error'));
    await page.locator('#start:not(:disabled)').waitFor();
    for (const next of ['current', 'unpublished', 'check_error']) {
      await page.evaluate(phase => {test.nextUpdate = phase;}, next);
      await page.locator('#checkUpdate').click();
      await page.waitForFunction(phase => test.update.phase === phase, next);
      assert.ok((await page.locator('#updateStatus').textContent()).length > 10);
      assert.equal((await page.locator('#updateStatus').textContent()).includes('%'), false);
    }
    await page.evaluate(() => {test.failUpdateSettings = true;});
    await page.locator('#automaticUpdates').click();
    await page.waitForFunction(() => document.getElementById('updateStatus').classList.contains('error'));
    assert.equal(await page.locator('#automaticUpdates').isChecked(), false);
    await page.evaluate(() => {test.failUpdateSettings = false;});
    await page.evaluate(() => {test.update.phase = 'settings_error'; test.listeners['update-changed']({payload: structuredClone(test.update)});});
    await page.locator('#automaticUpdates').check();
    await page.waitForFunction(() => test.update.automatic);
    assert.equal(await page.locator('#updateStatus').evaluate(element => element.classList.contains('error')), false);
    await page.evaluate(() => {test.nextUpdate = 'available';});
    await page.locator('#checkUpdate').click();
    await page.locator('#installUpdate').waitFor({state: 'visible'});
    for (const theme of ['light', 'dark']) {
      await page.locator('#theme').selectOption(theme);
      await page.setViewportSize({width: 470, height: 460});
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);
      await page.setViewportSize({width: 850, height: 670});
      await page.screenshot({path: path.join(output, 'updates-' + theme + '.png'), fullPage: true});
    }
    await page.locator('#automaticUpdates').focus();
    await page.keyboard.press('Space');
    await page.waitForFunction(() => !test.update.automatic);
    await page.reload();
    await page.locator('#manage:not(:disabled)').waitFor();
    await page.locator('#updates > summary').click();
    assert.equal(await page.locator('#automaticUpdates').isChecked(), false);
    checks.push('Update checks can be disabled and persist. Manual checking still works. Installation requires stopped Bridge and confirmation. Progress, cancellation and failure states work.');

    for (const theme of ['light', 'dark']) {
      const login = await context.newPage();
      await login.emulateMedia({colorScheme: theme});
      await login.goto(base + '/login');
      assert.equal(await login.locator('script').count(), 0);
      assert.equal(await login.locator('#brand svg').count(), 1);
      assert.equal(await login.locator('h1').textContent(), 'Berhasil masuk di PC');
      await login.screenshot({path: path.join(output, 'login-' + theme + '.png'), fullPage: true});
      await login.close();
    }
    checks.push('Login result renders in both themes with the shared wordmark and no scripts. No page errors.');

    await page.evaluate(() => {test.phase = 'stopped'; test.listeners['bridge-changed']();});
    await page.locator('#start:not(:disabled)').waitFor();
    for (const language of ['id', 'en']) {
      await page.locator('#language').selectOption(language);
      for (const theme of ['light', 'dark']) {
        await page.locator('#theme').selectOption(theme);
        await page.locator('#start').click();
        await page.waitForFunction(() => document.getElementById('message').textContent.includes('Google'));
        assert.equal(await page.locator('#startupProgress').isVisible(), false);
        const signInFooterHeight = await page.locator('footer').evaluate(element => element.offsetHeight);
        for (const completed of [0, 1]) {
          await page.evaluate(completed => {
            test.startup = {step: 'checking', completed, total: 2, title: 'D.C. 4 Plus Harmony'};
            test.listeners['bridge-changed']();
          }, completed);
          await page.waitForFunction(value => document.getElementById('startupProgress').value === value
            && document.getElementById('startupProgress').style.visibility === 'visible', completed);
          const message = await page.locator('#message').textContent();
          assert.ok(message.includes(language === 'id' ? 'Memeriksa game ' + (completed + 1) + ' dari 2' : 'Checking game ' + (completed + 1) + ' of 2'));
          assert.ok(message.includes('D.C. 4 Plus Harmony'));
          assert.equal(await page.locator('#startupProgress').getAttribute('max'), '2');
          assert.ok((await page.locator('#startupProgress').getAttribute('aria-valuetext')).startsWith(String(completed)));
          assert.equal(await page.locator('#startupProgress').getAttribute('aria-labelledby'), 'message');
          assert.equal(message.includes('browser'), false);
        }
        assert.equal(await page.locator('footer').evaluate(element => element.offsetHeight), signInFooterHeight);
        await page.setViewportSize({width: 470, height: 460});
        assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);
        await page.screenshot({path: path.join(output, 'startup-' + language + '-' + theme + '.png'), fullPage: true});
        await page.setViewportSize({width: 850, height: 670});
        await page.evaluate(() => {test.startup = {step: 'connecting'}; test.listeners['bridge-changed']();});
        await page.waitForFunction(expected => document.getElementById('message').textContent === expected, language === 'id' ? 'Menyiapkan koneksi HP…' : 'Preparing the phone connection…');
        assert.equal(await page.locator('#startupProgress').isVisible(), false);
        await page.locator('#stop').focus();
        await page.keyboard.press('Enter');
        await page.locator('#start:not(:disabled)').waitFor();
        assert.equal(await page.locator('#startupProgress').isVisible(), false);
      }
    }
    await page.locator('#start').click();
    await page.waitForFunction(() => test.phase === 'starting');
    await page.evaluate(() => {test.phase = 'error'; test.loginError = 'Google login timed out';});
    await page.waitForFunction(() => document.getElementById('message').classList.contains('error'));
    await page.locator('#start:not(:disabled)').waitFor();
    assert.equal(await page.locator('#startupProgress').isVisible(), false);
    checks.push('Sign-in, per-game progress and connection setup show their actual stage in both languages and themes. Progress is labelled, footer space is reserved, keyboard cancellation works, and polling recovers a missed startup event.');

    for (const language of ['id', 'en']) {
      await page.locator('#language').selectOption(language);
      for (const theme of ['light', 'dark']) {
        await page.locator('#theme').selectOption(theme);
        for (const [detail, expected] of [
          ['Google desktop login is not configured in this build', language === 'id' ? 'Konfigurasi login Google belum disertakan' : 'This Bridge package is missing'],
          ['Google rejected desktop OAuth client', 'GOOGLE_CLIENT_REJECTED'],
        ]) {
          await page.evaluate(detail => {
            test.phase = 'error'; test.loginError = detail; test.listeners['bridge-changed']();
          }, detail);
          await page.waitForFunction(expected => document.getElementById('message').textContent.includes(expected), expected);
          assert.equal(await page.locator('#message').evaluate(element => element.classList.contains('error')), true);
          assert.equal((await page.locator('#message').textContent()).includes('JSON'), false);
          assert.equal(await page.locator('#desktop').inputValue(), '');
          await page.locator('#start:not(:disabled)').waitFor();
          await page.setViewportSize({width: 470, height: 460});
          assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);
          await page.setViewportSize({width: 850, height: 670});
        }
        await page.screenshot({path: path.join(output, 'google-error-' + language + '-' + theme + '.png'), fullPage: true});
      }
    }
    await page.locator('#start').click();
    await page.waitForFunction(() => test.phase === 'starting');
    assert.equal(await page.locator('#message').evaluate(element => element.classList.contains('error')), false);
    await page.locator('#stop').click();
    await page.locator('#start:not(:disabled)').waitFor();
    checks.push('Google configuration errors explain the package problem in Indonesian and English, fit both themes and the minimum window size, keep JSON optional and allow retry.');
    for (const language of ['id', 'en']) {
      await page.locator('#language').selectOption(language);
      await page.evaluate(() => {
        localStorage.setItem('test-games', JSON.stringify([{profile: 'dconsen', name: 'Preserved custom name', data: 'C:/fixture/AdvData', executable: 'DCOnsen.exe'}]));
      });
      await page.reload();
      await page.locator('#start:not(:disabled)').waitFor();
      await page.locator('#advanced > summary').click();
      await page.locator('#check:not(:disabled)').waitFor();
      assert.equal(await page.locator('#games select').inputValue(), 'dconsen');
      assert.equal(await page.locator('#games option[value="dconsen"]').isDisabled(), true);
      await page.locator('#check').click();
      const expected = language === 'id' ? 'Remote Play belum tersedia' : 'Remote Play is unavailable';
      await page.waitForFunction(expected => document.getElementById('message').textContent.includes(expected), expected);
      await page.locator('#start').click();
      await page.waitForFunction(expected => document.getElementById('message').textContent.includes(expected), expected);
      assert.equal(await page.evaluate(() => test.calls.some(call => ['check_games', 'start_bridge', 'save_config'].includes(call.name))), false);
      assert.equal(await page.evaluate(() => test.config.games[0].profile), 'dconsen');
      assert.equal(await page.evaluate(() => test.config.games[0].name), 'Preserved custom name');
      await page.setViewportSize({width: 470, height: 460});
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);
      await page.setViewportSize({width: 850, height: 670});
    }
    checks.push('Denied legacy profiles keep their stored ID and custom name, show a disabled selection and explain the Remote Play restriction in both languages.');
    assert.deepEqual(errors, []);
    await fs.writeFile(path.join(output, 'results.json'), JSON.stringify({checks, contrasts}, null, 2));
    console.log(checks.map(check => 'PASS ' + check).join('\n'));
    console.log('Evidence ' + output);
  } finally {
    await browser.close();
    await new Promise(resolve => server.close(resolve));
  }
}

main().catch(error => {console.error(error); process.exitCode = 1;});
