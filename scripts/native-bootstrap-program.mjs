import assert from 'node:assert/strict';
import { parseUniqueJson } from './unique-json.mjs';

export function parseBootstrapCapture(bytes) {
  assert.ok(Buffer.isBuffer(bytes) && bytes.length > 0 && bytes.length <= 16 * 1024 * 1024,
    'invalid bootstrap JSON capture size');
  // Preserve a BOM so JSON parsing refuses it instead of silently stripping it.
  return parseUniqueJson(new TextDecoder('utf-8', { fatal: true, ignoreBOM: true }).decode(bytes));
}

const identifier = /^[A-Za-z][A-Za-z0-9-]{0,63}$/;
const logicalPath = /^(?:[A-Za-z0-9_-]+\/)*[A-Za-z0-9_-]+(?:\.[A-Za-z0-9_-]+)*$/;
function fields(value, keys) {
  assert.ok(value && typeof value === 'object' && !Array.isArray(value), 'invalid bootstrap program object');
  assert.deepEqual(Object.keys(value).sort(), [...keys].sort(), 'invalid bootstrap program fields');
}
function string(value, pattern) {
  assert.equal(typeof value, 'string', 'invalid bootstrap program string');
  assert.ok(value.length <= 256 && !value.includes('\0') && (!pattern || pattern.test(value)), 'invalid bootstrap program string');
  assert.equal(Buffer.from(value, 'utf8').toString('utf8'), value, 'invalid bootstrap program Unicode');
}

export function parseBootstrapProgram(bytes) {
  assert.ok(Buffer.isBuffer(bytes) && bytes.length > 0 && bytes.length <= 16384, 'invalid bootstrap program size');
  const text = new TextDecoder('utf-8', { fatal: true }).decode(bytes);
  assert.ok(Buffer.from(text, 'utf8').equals(bytes), 'noncanonical bootstrap program encoding');
  const program = JSON.parse(text);
  assert.equal(text, JSON.stringify(program) + '\n', 'noncanonical bootstrap program JSON');
  fields(program, ['version', 'stages']);
  assert.equal(program.version, 1, 'unsupported bootstrap program version');
  assert.ok(Array.isArray(program.stages) && program.stages.length > 0 && program.stages.length <= 64, 'invalid bootstrap program stages');
  const outputs = new Set(), builds = new Set();
  for (const row of program.stages) {
    fields(row, ['stage', 'generation', 'profile', 'binary', 'configs', 'sources', 'output', 'build']);
    string(row.stage); assert.ok(row.stage.length > 0, 'empty bootstrap stage');
    assert.ok(['seed', 'regenerated'].includes(row.generation), 'invalid bootstrap generation');
    assert.ok(['default', 'compiler'].includes(row.profile), 'invalid bootstrap resource profile');
    string(row.binary, identifier); string(row.output, identifier);
    string(row.build); assert.ok(row.build === '' || identifier.test(row.build), 'invalid bootstrap build identifier');
    assert.ok(!outputs.has(row.output), 'duplicate bootstrap output'); outputs.add(row.output);
    if (row.build) { assert.ok(!builds.has(row.build), 'duplicate bootstrap build'); builds.add(row.build); }
    assert.ok(row.configs && typeof row.configs === 'object' && !Array.isArray(row.configs), 'invalid bootstrap configs');
    assert.ok(Object.keys(row.configs).length <= 16, 'too many bootstrap configs');
    for (const [key, value] of Object.entries(row.configs)) { string(key, /^[a-z][a-z0-9.]*$/); string(value); }
    assert.ok(Array.isArray(row.sources) && row.sources.length <= 16, 'invalid bootstrap sources');
    const names = new Set();
    for (const grant of row.sources) {
      fields(grant, ['name', 'origin', 'key']); string(grant.name, logicalPath);
      assert.ok(['source', 'output'].includes(grant.origin), 'invalid bootstrap source origin');
      string(grant.key, grant.origin === 'source' ? logicalPath : identifier);
      assert.ok(!names.has(grant.name), 'duplicate bootstrap source name'); names.add(grant.name);
    }
  }
  return program;
}

// This transport has no compiler stages or dependency choices of its own.
export function executeBootstrapProgram(program, { binaries, sources, preflight, run, stageOutput, build }) {
  const availableBinaries = new Set(binaries.keys()), availableOutputs = new Set();
  for (const row of program.stages) {
    assert.ok(availableBinaries.has(row.binary), `bootstrap binary unavailable: ${row.binary}`);
    assert.ok(!row.build || !availableBinaries.has(row.build), `bootstrap build already exists: ${row.build}`);
    for (const grant of row.sources) {
      assert.ok((grant.origin === 'source' ? sources : availableOutputs).has(grant.key), `bootstrap input unavailable: ${grant.key}`);
    }
    availableOutputs.add(row.output);
    if (row.build) availableBinaries.add(row.build);
  }
  const outputs = new Map();
  for (const [index, row] of program.stages.entries()) {
    assert.ok(binaries.has(row.binary), `bootstrap binary unavailable: ${row.binary}`);
    assert.ok(!row.build || !binaries.has(row.build), `bootstrap build already exists: ${row.build}`);
    const grants = row.sources.map(grant => {
      const pool = grant.origin === 'source' ? sources : outputs;
      assert.ok(pool.has(grant.key), `bootstrap input unavailable: ${grant.key}`);
      return { origin: grant.origin, key: grant.key, path: pool.get(grant.key).path };
    });
    preflight(row, index);
    const bytes = run(binaries.get(row.binary), grants, row, index);
    assert.ok(Buffer.isBuffer(bytes) && bytes.length > 0 && bytes.length <= 16 * 1024 * 1024, 'invalid bootstrap output transport');
    const path = stageOutput(row.output, bytes, index);
    outputs.set(row.output, { bytes, path });
    if (row.build) binaries.set(row.build, build(row.build, bytes, row, index));
  }
  return outputs;
}
