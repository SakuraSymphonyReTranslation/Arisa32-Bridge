'use strict';

const assert = require('node:assert/strict');
const path = require('node:path');
const {spawnSync} = require('node:child_process');

const script = path.resolve(__dirname, '../check-google.cjs');
function check(secret, allow = '') {
  const result = spawnSync(process.execPath, [script], {
    encoding: 'utf8',
    env: {...process.env, ARISA32_GOOGLE_DESKTOP_CLIENT_SECRET: secret, ARISA32_ALLOW_UNCONFIGURED_GOOGLE: allow},
  });
  assert.ifError(result.error);
  return result;
}

for (const secret of ['', ' \n\t']) {
  const result = check(secret);
  assert.equal(result.status, 1);
  assert.match(result.stderr, /configuration is missing/);
}
assert.equal(check('', 'true').status, 1);
const unconfigured = check('', '1');
assert.equal(unconfigured.status, 0);
assert.match(unconfigured.stderr, /development tests only/);
for (const allow of ['', '1']) {
  const result = check('desktop-test-configuration', allow);
  assert.equal(result.status, 0);
  assert.match(result.stdout, /configuration supplied/);
  assert.doesNotMatch(result.stdout + result.stderr, /desktop-test-configuration/);
}
console.log('PASS Installer builds require Google Desktop configuration, development builds can opt out, and credential values stay out of output.');
