'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const { spawnSync } = require('node:child_process');
const path = require('node:path');

test('desktop packaging helpers keep MediaGUI layout and exclude yt-dlp', () => {
  const result = spawnSync(process.platform === 'win32' ? 'python' : 'python3', [path.join(__dirname, 'test_package_desktop.py')], {
    encoding: 'utf8',
  });
  assert.equal(result.status, 0, result.stderr || result.stdout);
});
