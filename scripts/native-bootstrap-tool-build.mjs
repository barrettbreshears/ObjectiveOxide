import assert from 'node:assert/strict';
import fs, { lstatSync, mkdtempSync } from 'node:fs';
import { join } from 'node:path';
import { systemCompiler } from './native-system-compiler.mjs';

export function buildBootstrapTool({ compiler, input, sources, reference, scratch, platform, label, run }) {
  assert.match(label, /^[a-z][a-z0-9-]{0,63}$/, 'invalid native bootstrap tool label');
  assert.ok(['darwin', 'linux'].includes(platform), 'unsupported native bootstrap tool platform');
  assert.ok(Buffer.isBuffer(reference) && reference.length > 0, 'missing native tool C reference');
  const buildCompiler = systemCompiler(platform);
  const work = mkdtempSync(join(scratch, `${label}-`));
  const source = join(work, 'program.c'), executable = join(work, 'program');
  const acknowledgement = run(compiler, ['--resource-profile', 'compiler',
    '--config', 'compiler.mode', 'build', '--config', 'compiler.input', input,
    '--config', 'build.platform', platform,
    ...sources.flatMap(({ logical, snapshot }) => ['--source', logical, snapshot]),
    '--output', 'build.source', source, '--execute', 'build.compiler', buildCompiler,
    '--execute-directory', 'build.work', work]);
  assert.equal(acknowledgement.toString(), 'native compiler build complete\n',
    'trusted starting image must support native compiler build mode');
  const sourceStat = lstatSync(source);
  assert.ok(sourceStat.isFile() && sourceStat.nlink === 1 && !(sourceStat.mode & 0o6000)
    && sourceStat.size > 0 && sourceStat.size === reference.length - 1,
  'invalid native bootstrap tool C snapshot');
  const descriptor = fs.openSync(source, fs.constants.O_RDONLY | fs.constants.O_NOFOLLOW | fs.constants.O_NONBLOCK);
  try {
    const opened = fs.fstatSync(descriptor);
    assert.ok(opened.isFile() && opened.dev === sourceStat.dev && opened.ino === sourceStat.ino
      && opened.nlink === 1 && opened.mode === sourceStat.mode && opened.size === sourceStat.size,
    'native bootstrap tool C snapshot changed before read');
    // One extra byte detects growth without an unbounded read or following a replacement path.
    const bytes = Buffer.alloc(reference.length);
    let count = 0;
    while (count < bytes.length) {
      const read = fs.readSync(descriptor, bytes, count, bytes.length - count, null);
      if (read === 0) break;
      count += read;
    }
    const after = fs.fstatSync(descriptor), pathAfter = lstatSync(source);
    assert.ok(after.nlink === 1 && after.mode === opened.mode && after.size === opened.size
      && after.mtimeMs === opened.mtimeMs && after.ctimeMs === opened.ctimeMs
      && pathAfter.dev === opened.dev && pathAfter.ino === opened.ino && pathAfter.isFile(),
    'native bootstrap tool C snapshot changed during read');
    // Emission prints one extra newline; native publication writes the lowered C directly.
    assert.deepEqual(Buffer.concat([bytes.subarray(0, count), Buffer.from('\n')]), reference,
      'native bootstrap tool build C differs from independent emission');
  } finally { fs.closeSync(descriptor); }
  const stat = lstatSync(executable);
  assert.ok(stat.isFile() && stat.nlink === 1 && (stat.mode & 0o111) && !(stat.mode & 0o6000)
    && stat.size >= 1 && stat.size <= 8 * 1024 * 1024, 'invalid native bootstrap tool executable');
  return executable;
}
