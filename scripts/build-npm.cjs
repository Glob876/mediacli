'use strict';

const { spawnSync } = require('node:child_process');
const { mkdirSync, copyFileSync, chmodSync, writeFileSync, rmSync } = require('node:fs');
const path = require('node:path');
const { targets, binaryPath } = require('../npm/platforms.cjs');
const root = path.resolve(__dirname, '..');
const { sourceHash, binaryHash } = require('./build-info.cjs');
const { version } = require('../package.json');

const requested = process.argv[2];
const selected = requested
  ? targets.filter(([, , target]) => target === requested)
  : targets.filter(([platform, arch]) => platform === process.platform && arch === process.arch);

if (!selected.length) {
  throw new Error(`Unsupported Rust build target: ${requested || process.platform + '/' + process.arch}`);
}

for (const [platform, arch, target] of selected) {
  const output = binaryPath(platform, arch);
  const outputDirectory = path.dirname(output);
  console.log(`Building ${platform}/${arch} (${target})...`);

  const result = spawnSync('cargo', ['build', '--release', '--locked', '--target', target], {
    cwd: root,
    stdio: 'inherit',
  });
  if (result.error) throw result.error;
  if (result.status !== 0) process.exit(result.status ?? 1);

  mkdirSync(outputDirectory, { recursive: true });
  const binaryName = platform === 'win32' ? 'mediacli.exe' : 'mediacli';
  copyFileSync(path.join(root, 'target', target, 'release', binaryName), output);
  if (platform !== 'win32') chmodSync(output, 0o755);

  // Keep npm platform packages small: external media tools are not bundled in npm.
  const extension = platform === 'win32' ? '.exe' : '';
  for (const stale of ['ffmpeg' + extension, 'ffprobe' + extension, 'deno' + extension, 'tools.json', 'licenses']) {
    rmSync(path.join(outputDirectory, stale), { recursive: true, force: true });
  }

  copyFileSync(path.join(root, 'LICENSE'), path.join(outputDirectory, 'LICENSE'));
  writeFileSync(
    path.join(outputDirectory, 'package.json'),
    JSON.stringify(
      {
        name: `@glob876/mediacli-${platform}-${arch}`,
        version,
        description: `MediaCLI native binary for ${platform}/${arch}`,
        license: 'MIT',
        os: [platform],
        cpu: [arch],
        repository: { type: 'git', url: 'git+https://github.com/Glob876/mediacli.git' },
        publishConfig: { access: 'public' },
      },
      null,
      2
    ) + '\n'
  );

  writeFileSync(
    path.join(outputDirectory, 'build.json'),
    JSON.stringify({ version, target, source: sourceHash(), binary: binaryHash(output) }) + '\n'
  );
}
