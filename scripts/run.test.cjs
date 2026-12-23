'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const { mkdtempSync, mkdirSync, copyFileSync, writeFileSync, readFileSync, rmSync } = require('node:fs');
const { tmpdir } = require('node:os');
const path = require('node:path');
const { spawnSync, spawn } = require('node:child_process');
const { once } = require('node:events');

function fixture(t) {
  const root = mkdtempSync(path.join(tmpdir(), 'mediacli-run-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  mkdirSync(path.join(root, 'tools'), { recursive: true });
  copyFileSync(path.join(__dirname, '../run.sh'), path.join(root, 'run.sh'));
  writeFileSync(path.join(root, 'tools/cargo'), `#!/usr/bin/env node
const fs = require('node:fs');
fs.mkdirSync('target/release', {recursive:true});
fs.writeFileSync('target/release/mediacli', ${JSON.stringify("#!/usr/bin/env node\nrequire('node:fs').writeFileSync('launch.json', JSON.stringify(process.argv.slice(2)));\n")}, {mode:0o755});
fs.writeFileSync('cargo-arguments.json', JSON.stringify(process.argv.slice(2)));
`, { mode: 0o755 });
  return { root, run: args => spawnSync('bash', [path.join(root, 'run.sh'), ...args], { cwd: tmpdir(), env: { ...process.env, PATH: `${path.join(root, 'tools')}${path.delimiter}${process.env.PATH}` }, encoding: 'utf8' }) };
}

for (const flag of ['--gui', '-g', '-e', '--electron']) {
  test(`run ${flag} launches the native gui subcommand from another directory`, { skip: process.platform === 'win32' }, t => {
    const { root, run } = fixture(t);
    const result = run([flag, '--mock']);
    assert.equal(result.status, 0, result.stderr);
    assert.deepEqual(JSON.parse(readFileSync(path.join(root, 'launch.json'), 'utf8')), ['gui', '--mock']);
    assert.deepEqual(JSON.parse(readFileSync(path.join(root, 'cargo-arguments.json'), 'utf8')), ['build', '--release', '--locked']);
  });
}

test('run defaults to TUI', { skip: process.platform === 'win32' }, t => {
  const { root, run } = fixture(t);
  const result = run([]);
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual(JSON.parse(readFileSync(path.join(root, 'launch.json'), 'utf8')), []);
});

test('run forwards CLI arguments to the Rust binary', { skip: process.platform === 'win32' }, t => {
  const { root, run } = fixture(t);
  const result = run(['probe', 'file with spaces.mp4', '--json']);
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual(JSON.parse(readFileSync(path.join(root, 'launch.json'), 'utf8')), ['probe', 'file with spaces.mp4', '--json']);
});

test('build rejects launch options before installing anything', { skip: process.platform === 'win32' }, () => {
  const result = spawnSync('bash', [path.join(__dirname, '../build.sh'), '--startelectron'], { encoding: 'utf8' });
  assert.equal(result.status, 2);
  assert.match(result.stderr, /Launch the application with .\/run.sh/);
});

test('run updates a binary while an earlier process is still running', { skip: process.platform === 'win32' }, async t => {
  const { root, run } = fixture(t);
  mkdirSync(path.join(root, 'dist'));
  const binary = path.join(root, 'dist/mediacli');
  copyFileSync('/bin/sleep', binary);
  const previous = spawn(binary, ['30']);
  t.after(() => previous.kill());
  await once(previous, 'spawn');
  const result = run([]);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(previous.exitCode, null);
  assert.deepEqual(JSON.parse(readFileSync(path.join(root, 'launch.json'), 'utf8')), []);
  previous.kill();
  await once(previous, 'exit');
});
