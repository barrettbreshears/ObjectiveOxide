import assert from 'node:assert/strict';
import fs from 'node:fs';

export function readCheckedFile(path, maximumBytes, validateStat = () => {}) {
  assert.ok(Number.isSafeInteger(maximumBytes) && maximumBytes >= 0, 'invalid evidence byte limit');
  assert.equal(typeof validateStat, 'function', 'invalid checked-file metadata validator');
  const stat = fs.lstatSync(path, { bigint: true });
  const sameSnapshot = other => other.isFile() && ['dev', 'ino', 'mode', 'nlink', 'size', 'mtimeNs', 'ctimeNs']
    .every(field => other[field] === stat[field]);
  assert.ok(stat.isFile() && stat.nlink === 1n && !(stat.mode & 0o6000n)
    && stat.size <= BigInt(maximumBytes), `invalid evidence file: ${path}`);
  validateStat(stat);
  const descriptor = fs.openSync(path, fs.constants.O_RDONLY | fs.constants.O_NOFOLLOW | fs.constants.O_NONBLOCK);
  try {
    const opened = fs.fstatSync(descriptor, { bigint: true });
    assert.ok(sameSnapshot(opened), 'evidence changed before read');
    const size = Number(opened.size);
    const bytes = Buffer.alloc(size + 1);
    let count = 0;
    while (count < bytes.length) {
      const read = fs.readSync(descriptor, bytes, count, bytes.length - count, null);
      if (!read) break;
      count += read;
    }
    const after = fs.fstatSync(descriptor, { bigint: true }), pathAfter = fs.lstatSync(path, { bigint: true });
    assert.ok(count === size && sameSnapshot(after) && sameSnapshot(pathAfter), 'evidence changed during read');
    return bytes.subarray(0, count);
  } finally { fs.closeSync(descriptor); }
}
