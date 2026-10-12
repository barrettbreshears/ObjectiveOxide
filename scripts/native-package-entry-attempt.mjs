import { entryInventoryDigest } from './native-package-entry-results.mjs';

export function classifyEntryAttempt(entry, result) {
  const diagnostic = value => String(value ?? '').slice(0,2048);
  const failed = (status, message) => ({entry,status,diagnostic:diagnostic(message)});
  if (result.error) return failed(result.error.code === 'ETIMEDOUT' ? 'timeout' : 'process-failed',result.error.message);
  if (result.signal || result.status !== 0) return failed('process-failed',result.stderr?.toString() || `exit=${result.status} signal=${result.signal}`);
  if (result.stderr?.length) return failed('invalid-output','unexpected stderr');
  try {
    const text = result.stdout.toString('utf8').trim();
    if (!Buffer.from(result.stdout.toString('utf8')).equals(result.stdout)) return failed('invalid-output','invalid UTF-8 output');
    if (!text || text.split('\n').length !== 1) return failed('invalid-output','expected exactly one JSON report');
    const report = JSON.parse(text);
    if (report.kind !== 'native-package-entry-check' || report.formatVersion !== 1) return failed('invalid-output','wrong report kind/version');
    if (report.valid === false) {
      if (Object.keys(report).sort().join(',') !== 'error,formatVersion,kind,valid' || typeof report.error !== 'string' || !report.error) return failed('invalid-output','malformed rejection');
      return failed('compiler-rejected',report.error);
    }
    if (report.valid !== true || report.error !== '' || report.inventory.kind !== 'native-package-entry-check-inventory'
      || report.inventory.formatVersion !== 1 || report.inventory.entry !== entry
      || report.inventorySha256 !== entryInventoryDigest(report.inventory) || report.entryCompilerChecksExecuted !== true
      || report.entryGraphAdmissionVerified !== false
      || ['entryTypecheckExecuted','packageTypecheckExecuted','defaultRustHostRemoved'].some(flag => report[flag] !== false)) return failed('invalid-output','invalid accepted report');
    return {entry,status:'accepted',inventorySha256:report.inventorySha256,report};
  } catch {
    return failed('invalid-output','malformed JSON report');
  }
}
