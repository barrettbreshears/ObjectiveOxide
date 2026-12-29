import {test} from 'node:test';
import assert from 'node:assert/strict';
import {mkdtempSync,writeFileSync,rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';

// Exercise actual native File grants: a supplied original must take precedence,
// and a missing original may use the shared image payload.
test('bootstrap input alias preserves explicit grant precedence', () => {
  const root=resolve(new URL('..',import.meta.url).pathname), dir=mkdtempSync(join(tmpdir(),'oxide-alias-test-'));
  const run=(cmd,args)=>{const r=spawnSync(cmd,args,{cwd:root,encoding:'utf8',timeout:120000}); assert.equal(r.status,0,r.stderr); return r.stdout;};
  try {
    const seed=join(dir,'seed'), driver=join(dir,'driver'), fixture=join(dir,'fixture.oox');
    run('cc',['-std=c11','-O0',join(root,'build/native-compiler.c'),'-o',seed]);
    run('cc',['-std=c11','-O0',join(root,'build/native-driver.c'),'-o',driver]);
    writeFileSync(fixture,'import "native-image-manifest.oox";\nfn main() { let m = NativeImageManifest; let selected = [m bootstrapSnapshot: "bootstrap/compiler/ooxc.oox"]; println(selected); if File.existsBytes(selected) { println(Bytes.sha256(File.readBytes(selected))); } }\n');
    const names=['native-image-manifest','native-bootstrap-evidence','native-image-integrity','artifact-digest','source-path','json-syntax-parser','json-string-codec'];
    const bc=join(dir,'fixture.bc'); writeFileSync(bc,run(seed,['--resource-profile','compiler','--config','compiler.mode','bytecode','--config','compiler.input','fixture.oox','--source','fixture.oox',fixture,...names.flatMap(n=>['--source',`${n}.oox`,join(root,'runtime',`${n}.oox`)])]));
    const c=join(dir,'fixture.c'), binary=join(dir,'fixture');
    const source=run(driver,['--resource-profile','compiler','--config','native.input','input.ooxbc','--source','input.ooxbc',bc]);
    assert.match(source,/^#define OOX_LINK_CRYPTO 1$/m);
    writeFileSync(c,source);
    run('cc',['-std=c11','-O0',c,'-o',binary,...(process.platform==='linux'?['-lcrypto']:[])]);
    const valid=join(dir,'valid'), corrupt=join(dir,'corrupt');writeFileSync(valid,'valid');writeFileSync(corrupt,'corrupt');
    const config=['--config','test','value'];
    const digest=value=>createHash('sha256').update(value).digest('hex');
    assert.equal(run(binary,[...config,'--asset','src/compiler/ooxc.oox',valid]),`src/compiler/ooxc.oox\n${digest('valid')}\n`);
    assert.equal(run(binary,[...config,'--asset','src/compiler/ooxc.oox',valid,'--asset','bootstrap/compiler/ooxc.oox',corrupt]),`bootstrap/compiler/ooxc.oox\n${digest('corrupt')}\n`);
    assert.equal(run(binary,[...config,'--asset','unrelated',valid]),'bootstrap/compiler/ooxc.oox\n');
  } finally {rmSync(dir,{recursive:true,force:true});}
});
