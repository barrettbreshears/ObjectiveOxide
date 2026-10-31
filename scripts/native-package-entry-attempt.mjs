import { entryInventoryDigest, validateSourcePaths } from './native-package-entry-results.mjs';
import { parseUniqueJson } from './unique-json.mjs';

function fields(value, expected) {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const actual = Object.keys(value).sort(), wanted = [...expected].sort();
  return actual.length === wanted.length && actual.every((key, index) => key === wanted[index]);
}
const hash = value => typeof value === 'string' && /^[0-9a-f]{64}$/.test(value);
const size = (value, maximum, minimum = 0) => Number.isSafeInteger(value) && value >= minimum && value <= maximum;

export function classifyEntryAttempt(entry, result) {
  const diagnostic = value => String(value ?? '').slice(0,2048);
  const failed = (status, message) => ({entry,status,diagnostic:diagnostic(message)});
  if (result.error) return failed(result.error.code === 'ETIMEDOUT' ? 'timeout' : 'process-failed',result.error.message);
  if (result.signal || result.status !== 0) return failed('process-failed',result.stderr?.toString() || `exit=${result.status} signal=${result.signal}`);
  if (result.signal !== null || !Buffer.isBuffer(result.stdout) || !Buffer.isBuffer(result.stderr)) return failed('invalid-output','invalid native capture');
  if (result.stdout.length > 2 * 1024 * 1024) return failed('invalid-output','native capture exceeds byte limit');
  if (result.stderr?.length) return failed('invalid-output','unexpected stderr');
  try {
    const text = result.stdout.toString('utf8').trim();
    if (!Buffer.from(result.stdout.toString('utf8')).equals(result.stdout)) return failed('invalid-output','invalid UTF-8 output');
    if (!text || text.split('\n').length !== 1) return failed('invalid-output','expected exactly one JSON report');
    const report = parseUniqueJson(text);
    if (report.kind !== 'native-package-entry-check' || report.formatVersion !== 1) return failed('invalid-output','wrong report kind/version');
    if (report.valid === false) {
      if (Object.keys(report).sort().join(',') !== 'error,formatVersion,kind,valid' || typeof report.error !== 'string' || !report.error) return failed('invalid-output','malformed rejection');
      return failed('compiler-rejected',report.error);
    }
    if (!fields(report, ['kind','formatVersion','valid','error','inventory','inventorySha256',
      'entryCompilerChecksExecuted','entryGraphAdmissionVerified','entryTypecheckExecuted','packageTypecheckExecuted','defaultRustHostRemoved'])
      || !fields(report.inventory, ['kind','formatVersion','entry','order','sourceCount','sourceBytes','tokenBytes','sourceSha256'])
      || report.valid !== true || report.error !== '' || report.inventory.kind !== 'native-package-entry-check-inventory'
      || report.inventory.formatVersion !== 1 || report.inventory.entry !== entry
      || !hash(report.inventorySha256) || report.entryCompilerChecksExecuted !== true
      || report.entryGraphAdmissionVerified !== false
      || ['entryTypecheckExecuted','packageTypecheckExecuted','defaultRustHostRemoved'].some(flag => report[flag] !== false)) return failed('invalid-output','invalid accepted report');
    const inventory = report.inventory;
    if (typeof inventory.order !== 'string' || !size(inventory.sourceCount,255,1)
      || !size(inventory.sourceBytes,4194304) || !size(inventory.tokenBytes,4194304,1)
      || !inventory.sourceSha256 || Object.getPrototypeOf(inventory.sourceSha256) !== Object.prototype) return failed('invalid-output','invalid accepted inventory');
    let order;
    try { order = validateSourcePaths(inventory.order.split('\n'),'entry order'); }
    catch { return failed('invalid-output','invalid accepted source paths'); }
    if (order.length !== inventory.sourceCount || order.at(-1) !== entry
      || !fields(inventory.sourceSha256, order) || !Object.values(inventory.sourceSha256).every(hash)) return failed('invalid-output','invalid accepted source inventory');
    // Canonicalize only after every inventory leaf is bounded and typed.
    if (report.inventorySha256 !== entryInventoryDigest(inventory)) return failed('invalid-output','invalid accepted report');
    return {entry,status:'accepted',inventorySha256:report.inventorySha256,report};
  } catch {
    return failed('invalid-output','malformed JSON report');
  }
}
