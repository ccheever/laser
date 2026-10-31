// [inferred] Evidence receipt before held-out timing; no source is changed by this script.
import {createHash} from 'node:crypto';
import {existsSync,readFileSync,readdirSync,writeFileSync} from 'node:fs';
import {dirname,join,relative,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
const here=dirname(fileURLToPath(import.meta.url)),root=resolve(here,'..');
const out=process.argv[2];if(!out||existsSync(out)) throw Error('usage: node freeze.mjs FRESH-OUTPUT.json');
const sha=p=>createHash('sha256').update(readFileSync(p)).digest('hex');
function walk(dir) {return readdirSync(dir,{withFileTypes:true}).sort((a,b)=>a.name.localeCompare(b.name,'en')).flatMap(e=>e.isDirectory()?walk(join(dir,e.name)):[join(dir,e.name)]);}
const sources=[...walk(join(root,'arm-c')),...walk(join(root,'harness/src')),
 ...['harness/Cargo.toml','harness/Cargo.lock','harness/build.rs','harness/generate.c','bench/inputs.mjs','bench/run.mjs','bench/analyze.mjs','bench/profile-gen.py','CONTRACT.md','proto/decode.s','proto/audit.py','proto/LICENSE.lz4'].map(p=>join(root,p))];
const manifest=JSON.parse(readFileSync(join(here,'raw/generated/manifest.json')));
writeFileSync(out,JSON.stringify({timestamp:new Date().toISOString(),status:'[observed] Source/binary freeze before held-out timing; design and tuning use parity only',
 parity:manifest.parity,heldout:manifest.heldout,binary_sha256:sha(join(root,'harness/target/release/decomp-harness')),
 manifest_sha256:sha(join(here,'raw/generated/manifest.json')),sources:Object.fromEntries(sources.map(p=>[relative(root,p),sha(p)]))},null,2)+'\n');
console.log(out);
