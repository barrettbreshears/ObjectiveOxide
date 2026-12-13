import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { systemCompiler } from './native-system-compiler.mjs';

function requireMethods(region, expected, label) {
  const methods = [...region.matchAll(/^[ \t]*msg\s+([^\s]+)/gm)].map(match => match[1]);
  assert.deepEqual(methods, expected, `unsupported ${label} replacement region`);
}

// Bootstrap bounded lexing using the trusted image's smaller compiler source.
// The final compiler is built from the unchanged current source, with no stubs.
export function bootstrapLexerSource(base, source) {
  const start = '\n    msg lex source: String -> String {', stop = '\n    msg lexImports ';
  const currentStart = source.indexOf(start), currentStop = source.indexOf(stop, currentStart);
  const baseStart = base.indexOf(start), baseStop = base.indexOf('\n    msg lexCursor ', baseStart);
  assert.ok(currentStart >= 0 && currentStop > currentStart && baseStart >= 0 && baseStop > baseStart,
    'unsupported bounded-lexer bootstrap layout');
  assert.equal(source.indexOf(start, currentStart + 1), -1, 'ambiguous current lexer');
  assert.equal(base.indexOf(start, baseStart + 1), -1, 'ambiguous seed lexer');
  assert.equal(source.indexOf(stop, currentStop + 1), -1, 'ambiguous current import lexer');
  assert.equal(base.indexOf('\n    msg lexCursor ', baseStop + 1), -1, 'ambiguous seed lexer cursor');
  requireMethods(source.slice(currentStart, currentStop), ['lex'], 'current lexer');
  requireMethods(base.slice(baseStart, baseStop), ['lex'], 'seed lexer');
  base = base.slice(0, baseStart) + source.slice(currentStart, currentStop) + base.slice(baseStop);
  for (const field of ['lexChunking', 'lexImportProjection', 'lexImportPath', 'lexImportTerminator']) {
    if (!base.includes(`var ${field}: Bool;`)) {
      assert.ok(base.includes('    var lexing: Bool;'));
      base = base.replace('    var lexing: Bool;', `    var lexing: Bool;\n\n    var ${field}: Bool;`);
      assert.ok(base.includes('        self.lexing = false;'));
      base = base.replace('        self.lexing = false;', `        self.lexing = false;\n        self.${field} = false;`);
    }
  }
  const loop = '    msg lexCursor cursor: &SourceCursor buffer tokens: &TokenBuffer {\n        while self.lexing {';
  assert.ok(base.includes(loop), 'unsupported lexer cursor bootstrap layout');
  base = base.replace(loop, `${loop}\n            if self.lexChunking {\n                if Number.isPositive(Number.subtract([tokens count], 16383)) {\n                    return;\n                }\n            }`);
  return base;
}

export function bootstrapScopedSource(base, source) {
  // The seed must emit scoped bodies too, or self-reproduction checks the old IR.
  const start = '\n    msg bytecodeStatements ', stop = '\n    msg bytecodeNextStatement ';
  const from = source.indexOf(start), to = source.indexOf(stop, from);
  const oldFrom = base.indexOf(start), oldTo = base.indexOf(stop, oldFrom);
  assert.ok(from >= 0 && to > from && oldFrom >= 0 && oldTo > oldFrom,
    'unsupported scoped bootstrap layout');
  assert.equal(source.indexOf(start, from + 1), -1, 'ambiguous current statement emitter');
  assert.equal(base.indexOf(start, oldFrom + 1), -1, 'ambiguous seed statement emitter');
  assert.equal(source.indexOf(stop, to + 1), -1, 'ambiguous current statement boundary');
  assert.equal(base.indexOf(stop, oldTo + 1), -1, 'ambiguous seed statement boundary');
  requireMethods(source.slice(from, to), ['bytecodeStatements', 'checkLexicalInstructions', 'hasInstructionName'], 'current statement');
  const oldRegion = base.slice(oldFrom, oldTo);
  const oldMethods = oldRegion.includes('\n    msg hasInstructionName ')
    ? ['bytecodeStatements', 'checkLexicalInstructions', 'hasInstructionName']
    : oldRegion.includes('\n    msg checkLexicalInstructions ')
      ? ['bytecodeStatements', 'checkLexicalInstructions'] : ['bytecodeStatements'];
  requireMethods(oldRegion, oldMethods, 'seed statement');
  base = base.slice(0, oldFrom) + source.slice(from, to) + base.slice(oldTo);
  if (!base.includes('var bytecodeCheckLexicalLocals: Bool;')) {
    assert.ok(base.includes('    var bytecodeBoundLocals: String;'));
    base = base.replace('    var bytecodeBoundLocals: String;',
      '    var bytecodeBoundLocals: String;\n\n    var bytecodeCheckLexicalLocals: Bool;');
    assert.ok(base.includes('        self.bytecodeBoundLocals = "";'));
    base = base.replace('        self.bytecodeBoundLocals = "";',
      '        self.bytecodeBoundLocals = "";\n        self.bytecodeCheckLexicalLocals = false;');
  }
  return base;
}

export function buildCurrentCompiler({ image, manifest, root, scratch, run }) {
  const runStage = (stage, command, args) => {
    try {
      return run(command, args);
    } catch (cause) {
      throw new Error(`current compiler ${stage} failed: ${cause.message}`, { cause });
    }
  };
  const sourceBytes = readFileSync(join(root, 'compiler/ooxc.oox'));
  const source = sourceBytes.toString('utf8');
  assert.ok(Buffer.from(source, 'utf8').equals(sourceBytes), 'current compiler source must be valid UTF-8');
  const imageSourceBytes = readFileSync(join(image, 'src/compiler/ooxc.oox'));
  const imageSource = imageSourceBytes.toString('utf8');
  assert.ok(Buffer.from(imageSource, 'utf8').equals(imageSourceBytes), 'seed image compiler source must be valid UTF-8');
  // A current-source image already contains the bounded lexer and scoped emitter.
  // Preserve it verbatim; the compatibility transforms are only for older seeds.
  const base = imageSource === source ? source : bootstrapScopedSource(bootstrapLexerSource(imageSource, source), source);
  const snapshot = join(scratch, 'current-compiler-source.oox');
  writeFileSync(snapshot, sourceBytes, { flag: 'wx' });
  const seed = join(scratch, 'bootstrap-seed.oox');
  const seedBytes = Buffer.from(base, 'utf8');
  writeFileSync(seed, seedBytes, { flag: 'wx' });
  const snapshots = [[snapshot, sourceBytes, 'current compiler source'], [seed, seedBytes, 'bootstrap seed source']];
  const checkSnapshot = () => {
    for (const [path, expected, label] of snapshots) {
      assert.ok(readFileSync(path).equals(expected), `${label} snapshot changed`);
    }
  };
  const seedDirectory = join(scratch, 'seed-compiler');
  runStage('seed build', join(image, manifest.commandEntrypoint), ['build', seed, seedDirectory,
    '--resource-profile', 'compiler']);
  checkSnapshot();
  const seedCompiler = join(seedDirectory, 'program');
  const artifact = join(scratch, 'current-compiler.ooxbc');
  const bytes = runStage('source emission', seedCompiler, ['--resource-profile', 'compiler', '--config', 'compiler.mode', 'bytecode',
    '--config', 'compiler.input', 'ooxc.oox', '--source', 'ooxc.oox', snapshot]);
  checkSnapshot();
  assert.ok(bytes.toString().startsWith('oox-bytecode 1\n'), 'current compiler emission failed');
  writeFileSync(artifact, bytes, { flag: 'wx' });
  snapshots.push([artifact, Buffer.from(bytes), 'compiler bytecode']);
  const c = runStage('bytecode lowering', join(image, manifest.commandEntrypoint), ['lower', artifact, '--resource-profile', 'compiler']);
  checkSnapshot();
  const cPath = join(scratch, 'current-compiler.c'), binary = join(scratch, 'current-compiler');
  writeFileSync(cPath, c, { flag: 'wx' });
  snapshots.push([cPath, Buffer.from(c), 'lowered compiler C']);
  runStage('C compilation', systemCompiler(), ['-std=c11', '-O2', ...(process.platform === 'linux' ? ['-B/usr/bin/'] : []),
    cPath, '-o', binary, ...(process.platform === 'linux' ? ['-lcrypto'] : [])]);
  checkSnapshot();
  const again = runStage('self-reproduction', binary, ['--resource-profile', 'compiler', '--config', 'compiler.mode', 'bytecode',
    '--config', 'compiler.input', 'ooxc.oox', '--source', 'ooxc.oox', snapshot]);
  checkSnapshot();
  assert.ok(Buffer.from(again).equals(Buffer.from(bytes)), 'current unified compiler self-bytecode differs');
  const digest = value => createHash('sha256').update(value).digest('hex');
  return { binary, artifact, bytes, c, sourceSha256: digest(sourceBytes),
    seedSourceSha256: digest(seedBytes), bytecodeSha256: digest(bytes), loweredCSha256: digest(c) };
}
