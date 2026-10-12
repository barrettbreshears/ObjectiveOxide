import assert from 'node:assert/strict';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { verifyCompilerImage } from './native-compiler-image.mjs';
import { systemCompiler } from './native-system-compiler.mjs';
import { buildCurrentCompiler } from './native-current-compiler.mjs';

assert.equal(process.argv.length,3,'usage: native-lexer-chunks-smoke.mjs <trusted-native-image>');
const image = resolve(process.argv[2]), manifest = verifyCompilerImage(image);
const root = fileURLToPath(new URL('..',import.meta.url));
const scratch = mkdtempSync(join(tmpdir(),'oxide-lexer-chunks-'));
let cases = 0;
function run(command,args,env = {}) {
  const result = spawnSync(command,args,{cwd:scratch,env,timeout:170000,maxBuffer:2 * 1024 * 1024});
  assert.ifError(result.error); assert.equal(result.signal,null);
  assert.equal(result.status,0,result.stderr.toString()); assert.equal(result.stderr.length,0,result.stderr.toString());
  return result.stdout;
}
try {
  const current = buildCurrentCompiler({image,manifest,root,scratch,run});
  const artifact = join(scratch,'driver.ooxbc'), source = join(scratch,'driver.c');
  writeFileSync(artifact,run(current.binary,['--resource-profile','compiler','--config','compiler.mode','bytecode',
    '--config','compiler.input','driver.oox','--source','driver.oox',join(root,'compiler-lexer-chunks-driver.oox'),
    '--source','compiler/ooxc.oox',join(root,'compiler/ooxc.oox')]));
  writeFileSync(source,run(join(image,manifest.commandEntrypoint),['lower',artifact,'--resource-profile','compiler']));
  const input = join(scratch,'input');
  for (const sanitized of [false,true]) {
    const binary = join(scratch,sanitized ? 'sanitized' : 'optimized');
    run(systemCompiler(),['-std=c11',...(sanitized ? ['-O1','-fsanitize=address,undefined','-fno-sanitize-recover=all'] : ['-O2']),
      ...(process.platform === 'linux' ? ['-B/usr/bin/'] : []),source,'-o',binary,
      ...(process.platform === 'linux' ? ['-lcrypto'] : [])]);
    const env = sanitized ? {ASAN_OPTIONS:'symbolize=0',UBSAN_OPTIONS:'halt_on_error=1'} : {};
    function check(text,expected,mode = 'lex') {
      writeFileSync(input,text);
      try {
        assert.equal(run(binary,['--resource-profile','compiler','--config','lexer.input','input',
          '--config','lexer.mode',mode,'--source','input',input],env).toString(),`${expected}\n`);
      } catch (error) {
        throw new Error(`lexer chunk case ${mode}, ${Buffer.byteLength(text)} input bytes`, {cause:error});
      }
      cases++;
    }
    for (const count of [16383,16384,16385,32768,65536,65537]) {
      const expected = Array(count).fill('ident a').join('\n');
      check('a '.repeat(count),expected);
      const prefix = Array(count).fill('ident a').join('\n');
      check(`${prefix}\nfn\nident main\nlparen\nrparen\nlbrace\nrbrace`,expected,'strip');
    }
    const prefix = Array(16383).fill('ident a').join('\n');
    check(`${'a '.repeat(16383)}@ ignored`,`${prefix}\nunexpected @`);
    check(`${'a '.repeat(16383)}"unterminated`,`${prefix}\nunterminated_string`);
    check('', '');
  }
  console.log(JSON.stringify({cases,normalAndSanitized:true,exactChunkBoundaries:true,
    nativeCurrentCompiler:true,selfBytecodeReproduced:true,productionAccepted:false}));
} finally {rmSync(scratch,{recursive:true,force:true});}
