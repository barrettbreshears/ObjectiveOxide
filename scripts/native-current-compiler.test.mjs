import assert from 'node:assert/strict';
import test from 'node:test';
import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync, mkdtempSync, mkdirSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { bootstrapLexerSource, bootstrapScopedSource, buildCurrentCompiler } from './native-current-compiler.mjs';

const base = `class OxCompiler {
    var lexing: Bool;
    init {
        self.lexing = false;
    }
    msg retained -> String { return "retained"; }
    msg lex source: String -> String {
        return "old lexer";
    }
    msg lexCursor cursor: &SourceCursor buffer tokens: &TokenBuffer {
        while self.lexing {
            self.lexing = false;
        }
    }
}
`;
const current = readFileSync(new URL('../compiler/ooxc.oox', import.meta.url),'utf8');

test('bootstrap seed only replaces the lexer and preserves trusted older compiler logic', () => {
  const seed = bootstrapLexerSource(base,current);
  assert.ok(seed.includes('msg retained -> String { return "retained"; }'));
  assert.ok(!seed.includes('old lexer'));
  assert.ok(!seed.includes('class CompilerLocalFlow'));
  assert.ok(!seed.includes('checkLinkedTokens'));
  assert.ok(seed.includes('tokens = TokenBuffer.new();'));
  assert.ok(seed.includes('Number.subtract([tokens count], 16383)'));
  for (const field of ['lexChunking','lexImportProjection','lexImportPath','lexImportTerminator']) {
    assert.equal(seed.split(`var ${field}: Bool;`).length,2);
    assert.ok(seed.includes(`self.${field} = false;`));
  }
});

test('bootstrap lexer transformation refuses unsupported or ambiguous layouts', () => {
  assert.throws(() => bootstrapLexerSource('',current),/unsupported/);
  assert.throws(() => bootstrapLexerSource(base,''),/unsupported/);
  assert.throws(() => bootstrapLexerSource(base,current + '\n    msg lex source: String -> String {'),/ambiguous/);
  assert.throws(() => bootstrapLexerSource(base + '\n    msg lex source: String -> String {',current),/ambiguous/);
  assert.throws(() => bootstrapLexerSource(base.replace('while self.lexing {','while false {'),current),/cursor/);
});

test('lexer seed refuses intervening methods rather than silently deleting them', () => {
  const marker = '\n    msg lexCursor ';
  for (const method of ['lexImports', 'retainedHelper']) {
    const changed = base.replace(marker, `\n    msg ${method} -> String { return "preserve"; }${marker}`);
    assert.throws(() => bootstrapLexerSource(changed, current), /seed lexer replacement region/);
  }
  for (const indentation of ['', '  ', '\t']) {
    const changed = base.replace(marker, `\n${indentation}msg retainedHelper -> String { return "preserve"; }${marker}`);
    assert.throws(() => bootstrapLexerSource(changed, current), /seed lexer replacement region/);
  }
  const changedCurrent = current.replace('\n    msg lexImports ', '\n    msg retainedHelper -> String { return "preserve"; }\n    msg lexImports ');
  assert.throws(() => bootstrapLexerSource(base, changedCurrent), /current lexer replacement region/);
  assert.throws(() => bootstrapLexerSource(base + marker, current), /ambiguous seed lexer cursor/);
  assert.throws(() => bootstrapLexerSource(base, current + '\n    msg lexImports '), /ambiguous current import lexer/);
});

test('scoped seed copies the complete statement emitter and its lexical checker without stubs', () => {
  const seedBase = base.replace('    var lexing: Bool;', '    var lexing: Bool;\n    var bytecodeBoundLocals: String;')
    .replace('        self.lexing = false;', '        self.lexing = false;\n        self.bytecodeBoundLocals = "";')
    .replace('    msg retained', '    msg bytecodeStatements tokens: &String -> String { return "old statements"; }\n    msg bytecodeNextStatement cursor: &TokenCursor buffer statement: &TokenBuffer {}\n    msg retained');
  const seed = bootstrapScopedSource(seedBase, current);
  const start = current.indexOf('\n    msg bytecodeStatements ');
  const stop = current.indexOf('\n    msg bytecodeNextStatement ', start);
  assert.ok(seed.includes(current.slice(start, stop)));
  assert.ok(!seed.includes('old statements'));
  assert.ok(seed.includes('msg retained -> String { return "retained"; }'));
  assert.ok(seed.includes('self.bytecodeCheckLexicalLocals = false;'));
  assert.throws(() => bootstrapScopedSource('', current), /unsupported/);
  assert.throws(() => bootstrapScopedSource(seedBase, ''), /unsupported/);
  assert.throws(() => bootstrapScopedSource(seedBase + '\n    msg bytecodeStatements ', current), /ambiguous/);
  assert.throws(() => bootstrapScopedSource(seedBase, current + '\n    msg bytecodeStatements '), /ambiguous/);
  const boundary = '\n    msg bytecodeNextStatement ';
  const extra = '\n    msg retainedHelper -> String { return "preserve"; }';
  assert.throws(() => bootstrapScopedSource(seedBase.replace(boundary, extra + boundary), current), /seed statement replacement region/);
  assert.throws(() => bootstrapScopedSource(seedBase, current.replace(boundary, extra + boundary)), /current statement replacement region/);
  assert.throws(() => bootstrapScopedSource(seedBase + boundary, current), /ambiguous seed statement boundary/);
  assert.throws(() => bootstrapScopedSource(seedBase, current + boundary), /ambiguous current statement boundary/);
  const refreshed = bootstrapScopedSource(seed, current);
  assert.equal(refreshed, seed, 'already scoped seed transformation must preserve all bytes');
});

function snapshotFixture(action) {
  const directory = mkdtempSync(join(tmpdir(), 'oxide-source-snapshot-'));
  const root = join(directory, 'repo'), image = join(directory, 'image'), scratch = join(directory, 'scratch');
  mkdirSync(join(root, 'compiler'), { recursive: true });
  mkdirSync(join(image, 'src/compiler'), { recursive: true });
  mkdirSync(scratch);
  const sourcePath = join(root, 'compiler/ooxc.oox');
  writeFileSync(sourcePath, current);
  const seedBase = base.replace('    var lexing: Bool;', '    var lexing: Bool;\n    var bytecodeBoundLocals: String;')
    .replace('        self.lexing = false;', '        self.lexing = false;\n        self.bytecodeBoundLocals = "";')
    .replace('    msg retained', '    msg bytecodeStatements tokens: &String -> String { return "old statements"; }\n    msg bytecodeNextStatement cursor: &TokenCursor buffer statement: &TokenBuffer {}\n    msg retained');
  writeFileSync(join(image, 'src/compiler/ooxc.oox'), seedBase);
  try {
    return action({ root, image, scratch, sourcePath, manifest: { commandEntrypoint: 'bin/oox' } });
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}

function mockBuildRun(fixture, hook = () => {}) {
  let emission = 0;
  return (command, args) => {
    const grant = args.indexOf('--source');
    if (grant >= 0) {
      const snapshot = args[grant + 2];
      assert.notEqual(snapshot, fixture.sourcePath);
      assert.ok(readFileSync(snapshot).equals(Buffer.from(current, 'utf8')), 'stage must consume captured source bytes');
      hook(`emit-${++emission}`, snapshot);
      return Buffer.from('oox-bytecode 1\nmodule snapshot\n');
    }
    hook(args[0], join(fixture.scratch, 'current-compiler-source.oox'));
    return Buffer.from(args[0] === 'lower' ? 'mock C output\n' : '');
  };
}

test('current-source seed is preserved byte-for-byte', () => {
  snapshotFixture(fixture => {
    writeFileSync(join(fixture.image, 'src/compiler/ooxc.oox'), current);
    const result = buildCurrentCompiler({ ...fixture, run: mockBuildRun(fixture) });
    assert.equal(readFileSync(join(fixture.scratch, 'bootstrap-seed.oox'), 'utf8'), current);
    assert.equal(result.seedSourceSha256, createHash('sha256').update(current).digest('hex'));
  });
});

test('failed compiler stages retain the original error and stop subsequent execution', () => {
  const stages = ['seed build', 'source emission', 'bytecode lowering', 'C compilation', 'self-reproduction'];
  for (const [failedIndex, stage] of stages.entries()) {
    for (const code of ['ETIMEDOUT', 'ENOBUFS', 'ENOENT']) {
      snapshotFixture(fixture => {
        const cause = Object.assign(new Error(`child failure ${code}`), { code, signal: 'SIGTERM' });
        const mock = mockBuildRun(fixture);
        let calls = 0;
        const run = (command, args) => {
          if (calls++ === failedIndex) throw cause;
          return mock(command, args);
        };
        assert.throws(() => buildCurrentCompiler({ ...fixture, run }), error => {
          assert.equal(error.message, `current compiler ${stage} failed: child failure ${code}`);
          assert.equal(error.cause, cause);
          assert.equal(error.cause.code, code);
          assert.equal(error.cause.signal, 'SIGTERM');
          return true;
        });
        assert.equal(calls, failedIndex + 1, 'failed stage must not continue');
      });
    }
  }
});

test('both compiler stages consume one captured source even if the repository changes', () => {
  snapshotFixture(fixture => {
    const run = mockBuildRun(fixture, stage => {
      if (stage === 'emit-1') writeFileSync(fixture.sourcePath, 'repository changed during bootstrap');
    });
    const result = buildCurrentCompiler({ ...fixture, run });
    const digest = value => createHash('sha256').update(value).digest('hex');
    assert.equal(result.sourceSha256, digest(current));
    assert.equal(result.seedSourceSha256, digest(readFileSync(join(fixture.scratch, 'bootstrap-seed.oox'))));
    assert.equal(result.bytecodeSha256, digest(result.bytes));
    assert.equal(result.loweredCSha256, digest(result.c));
    assert.equal(readFileSync(fixture.sourcePath, 'utf8'), 'repository changed during bootstrap');
  });
});

test('snapshot modification at either stage or seed construction refuses acceptance', () => {
  for (const changedStage of ['build', 'emit-1', 'emit-2', 'lower']) {
    snapshotFixture(fixture => {
      const run = mockBuildRun(fixture, (stage, snapshot) => {
        if (stage === changedStage) writeFileSync(snapshot, 'tampered snapshot');
      });
      assert.throws(() => buildCurrentCompiler({ ...fixture, run }), /source snapshot changed/);
    });
    snapshotFixture(fixture => {
      const run = mockBuildRun(fixture, stage => {
        if (stage === changedStage) writeFileSync(join(fixture.scratch, 'bootstrap-seed.oox'), 'tampered seed');
      });
      assert.throws(() => buildCurrentCompiler({ ...fixture, run }), /seed source snapshot changed/);
    });
  }
});

test('source snapshots reject invalid UTF-8 and cannot overwrite existing files', () => {
  snapshotFixture(fixture => {
    writeFileSync(fixture.sourcePath, Buffer.from([0xc3, 0x28]));
    assert.throws(() => buildCurrentCompiler({ ...fixture, run: mockBuildRun(fixture) }), /valid UTF-8/);
  });
  snapshotFixture(fixture => {
    writeFileSync(join(fixture.image, 'src/compiler/ooxc.oox'), Buffer.from([0xc3, 0x28]));
    assert.throws(() => buildCurrentCompiler({ ...fixture, run: mockBuildRun(fixture) }), /valid UTF-8/);
  });
  snapshotFixture(fixture => {
    const snapshot = join(fixture.scratch, 'current-compiler-source.oox');
    writeFileSync(snapshot, 'existing evidence');
    assert.throws(() => buildCurrentCompiler({ ...fixture, run: mockBuildRun(fixture) }), { code: 'EEXIST' });
    assert.equal(readFileSync(snapshot, 'utf8'), 'existing evidence');
  });
  snapshotFixture(fixture => {
    const seed = join(fixture.scratch, 'bootstrap-seed.oox');
    writeFileSync(seed, 'existing seed evidence');
    assert.throws(() => buildCurrentCompiler({ ...fixture, run: mockBuildRun(fixture) }), { code: 'EEXIST' });
    assert.equal(readFileSync(seed, 'utf8'), 'existing seed evidence');
  });
});

test('captured source does not waive exact bytecode self-reproduction', () => {
  snapshotFixture(fixture => {
    const mock = mockBuildRun(fixture);
    let emissions = 0;
    const run = (command, args) => {
      const output = mock(command, args);
      if (args.includes('--source') && ++emissions === 2) return Buffer.from('oox-bytecode 1\nmodule changed\n');
      return output;
    };
    assert.throws(() => buildCurrentCompiler({ ...fixture, run }), /self-bytecode differs/);
  });
});

test('lowering and execution refuse changed bytecode or C snapshots', () => {
  for (const [name, stages, diagnostic] of [
    ['current-compiler.ooxbc', ['lower', '-std=c11', 'emit-2'], /compiler bytecode snapshot changed/],
    ['current-compiler.c', ['-std=c11', 'emit-2'], /lowered compiler C snapshot changed/],
  ]) {
    for (const changedStage of stages) {
      snapshotFixture(fixture => {
        const run = mockBuildRun(fixture, stage => {
          if (stage === changedStage) writeFileSync(join(fixture.scratch, name), 'tampered artifact');
        });
        assert.throws(() => buildCurrentCompiler({ ...fixture, run }), diagnostic);
      });
    }
  }
});

test('intermediate artifact creation never overwrites existing evidence', () => {
  for (const name of ['current-compiler.ooxbc', 'current-compiler.c']) {
    snapshotFixture(fixture => {
      const path = join(fixture.scratch, name);
      writeFileSync(path, 'existing artifact evidence');
      assert.throws(() => buildCurrentCompiler({ ...fixture, run: mockBuildRun(fixture) }), { code: 'EEXIST' });
      assert.equal(readFileSync(path, 'utf8'), 'existing artifact evidence');
    });
  }
});
