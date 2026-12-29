'use strict';

const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const release = 'https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/';

function packageMap(platform, files) {
  const patterns = {
    'Windows-x64': [['windows-x86_64-nsis', /-setup\.exe$/], ['windows-x86_64-msi', /\.msi$/]],
    'Linux-x64': [['linux-x86_64-appimage', /\.AppImage$/], ['linux-x86_64-deb', /\.deb$/], ['linux-x86_64-rpm', /\.rpm$/]],
    'macOS-Apple-Silicon': [['darwin-aarch64-app', /\.app\.tar\.gz$/]],
    'macOS-Intel': [['darwin-x86_64-app', /\.app\.tar\.gz$/]],
  };
  assert.ok(patterns[platform], 'Unknown build platform');
  return patterns[platform].map(([target, pattern]) => {
    const matches = files.filter(file => pattern.test(file));
    assert.equal(matches.length, 1, 'Expected one updater package for ' + target);
    return [target, matches[0]];
  });
}

function fragment(directory, platform, version) {
  assert.match(version, /^\d+\.\d+\.\d+$/);
  const platforms = {};
  for (const [target, name] of packageMap(platform, fs.readdirSync(directory))) {
    const signature = fs.readFileSync(path.join(directory, name + '.sig'), 'utf8').trim();
    assert.ok(signature.length > 40, 'Missing updater signature');
    platforms[target] = {signature, url: release + 'v' + version + '/' + encodeURIComponent(name)};
  }
  return {version, platforms};
}

function merge(directory, version) {
  const platforms = {};
  const fragments = fs.readdirSync(directory, {recursive: true}).filter(file => /^update-.*\.json$/.test(path.basename(file)));
  assert.equal(fragments.length, 4, 'Expected all four desktop builds');
  for (const file of fragments) {
    const value = JSON.parse(fs.readFileSync(path.join(directory, file), 'utf8'));
    assert.equal(value.version, version);
    for (const [target, data] of Object.entries(value.platforms)) {
      assert.equal(platforms[target], undefined, 'Duplicate updater target');
      assert.ok(data.url.startsWith(release + 'v' + version + '/'));
      platforms[target] = data;
    }
  }
  assert.equal(Object.keys(platforms).length, 7, 'Expected every installer format');
  return {version, notes: 'Arisa32 Bridge ' + version, pub_date: new Date().toISOString(), platforms};
}

if (require.main === module) {
  const [mode, directory, platform] = process.argv.slice(2);
  const version = JSON.parse(fs.readFileSync(path.join(__dirname, 'src-tauri/tauri.conf.json'), 'utf8')).version;
  const result = mode === 'merge' ? merge(directory, version) : fragment(directory, platform, version);
  const name = mode === 'merge' ? 'latest.json' : 'update-' + platform + '.json';
  fs.writeFileSync(path.join(directory, name), JSON.stringify(result, null, 2) + '\n');
  console.log('Wrote ' + name);
}

module.exports = {packageMap, fragment, merge};
