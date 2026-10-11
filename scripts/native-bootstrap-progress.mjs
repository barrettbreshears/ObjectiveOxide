import { lstatSync } from 'node:fs';
import { join } from 'node:path';

// File presence is diagnostic only: publication is not stage acceptance.
export function bootstrapProgress(scratch, stages, inspect = lstatSync) {
  const present = name => {
    try {
      const stat = inspect(join(scratch, name));
      return stat.isFile() && !stat.isSymbolicLink();
    } catch {
      return false;
    }
  };
  const published = stages.map((row, index) => ({ index, stage: row.stage,
    outputPublished: present(row.output),
    ...(row.build ? { buildSourcePublished: present(`${row.build}.c`),
      buildFilePresent: present(row.build) } : {}),
  }));
  return { diagnosticOnly: true, stageAcceptanceEstablished: false,
    seedFilesPresent: ['seed-compiler', 'seed-driver'].map(name => ({ name, present: present(name) })),
    stages: published };
}
