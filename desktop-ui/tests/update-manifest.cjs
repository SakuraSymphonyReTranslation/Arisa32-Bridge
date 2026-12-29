'use strict';

const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const {packageMap, fragment, merge} = require('../update-manifest.cjs');

const temporary = fs.mkdtempSync(path.join(os.tmpdir(), 'arisa32-manifest-'));
const fixtures = {
  'Windows-x64': ['Bridge_0.1.0_x64-setup.exe', 'Bridge_0.1.0_x64.msi'],
  'Linux-x64': ['Bridge_0.1.0_amd64.deb', 'Bridge-0.1.0-1.x86_64.rpm', 'Bridge_0.1.0_amd64.AppImage'],
  'macOS-Apple-Silicon': ['Bridge_aarch64.app.tar.gz'],
  'macOS-Intel': ['Bridge_x64.app.tar.gz'],
};
for (const [platform, files] of Object.entries(fixtures)) {
  const directory = path.join(temporary, platform);
  fs.mkdirSync(directory);
  for (const file of files) {
    fs.writeFileSync(path.join(directory, file), 'Package fixture for manifest tests');
    fs.writeFileSync(path.join(directory, file + '.sig'), 'Test signature placeholder. Cryptographic checks run separately.');
  }
  assert.equal(packageMap(platform, fs.readdirSync(directory)).length, files.length);
  fs.writeFileSync(path.join(directory, 'update-' + platform + '.json'), JSON.stringify(fragment(directory, platform, '0.1.0')));
}
assert.equal(Object.keys(merge(temporary, '0.1.0').platforms).length, 7);
assert.throws(() => merge(temporary, '0.2.0'));
assert.throws(() => packageMap('Linux-x64', ['one.AppImage']));
assert.throws(() => packageMap('Windows-x64', ['a-setup.exe', 'b-setup.exe', 'one.msi']));
console.log('PASS Seven installer targets, missing packages, duplicates and version mismatch.');
console.log('Evidence ' + temporary);
