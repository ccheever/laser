// [inferred] Membership fixed before any measurement. No corpus bytes are tracked.
import {createHash} from 'node:crypto';
import {existsSync,mkdirSync,readFileSync,readdirSync,writeFileSync} from 'node:fs';
import {dirname,join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {execFileSync} from 'node:child_process';
const here=dirname(fileURLToPath(import.meta.url));
const supplied=join(here,'raw/supplied'), generated=join(here,'raw/generated');
const sha=x=>createHash('sha256').update(x).digest('hex');
const archives={
  'lz4-1.10.0.tar.gz':'537512904744b35e232912055ccf8ec66d768639ff3abe5788d90d792ec5f48b',
  'silesia.zip':'0626e25f45c0ffb5dc801f13b7c82a3b75743ba07e3a71835a41e3d9f63c77af'
};
for(const [name,hash] of Object.entries(archives)) if(sha(readFileSync(join(supplied,name)))!==hash) throw Error(`${name}: SHA-256 mismatch`);
const generator=join(here,'raw/build/lz4-generate');
if(!existsSync(generator)) throw Error('build the Rust harness first (it builds the hash-verified generator)');
mkdirSync(generated,{recursive:true});
const corpus=join(generated,'silesia');mkdirSync(corpus,{recursive:true});
execFileSync('unzip',['-oq',join(supplied,'silesia.zip'),'-d',corpus]);
const parity=['dickens','mozilla','mr','nci','ooffice','xml'];
const heldout=['osdb','reymont','samba','sao','webster','x-ray'];
const names=readdirSync(corpus).filter(n=>!n.startsWith('.')).sort();
if(JSON.stringify(names)!==JSON.stringify([...parity,...heldout].sort())) throw Error(`unexpected corpus members: ${names}`);
const entries=[];
for(const name of names) {
  const raw=join(corpus,name), data=readFileSync(raw), hash=sha(data);
  for(const level of ['fast','hc9']) for(const block of ['64k','whole']) {
    const path=join(generated,`${name}-${level}-${block}.l4s0`);
    execFileSync(generator,[raw,path,block==='whole'?'0':'65536',level]);
    const compressed=readFileSync(path);
    entries.push({name:`${name}-${level}-${block}`,file:name,set:parity.includes(name)?'parity':'heldout',level,block,
      bytes:data.length,raw_sha256:hash,sha256:sha(compressed),pack_bytes:compressed.length,blocks:compressed.readUInt32LE(4),path:resolve(path),raw:resolve(raw)});
  }
}
const manifest={schema:1,archives,selection:'Six named parity files, six different held-out files; fixed in source before timing.',parity,heldout,entries};
writeFileSync(join(generated,'manifest.json'),JSON.stringify(manifest,null,2)+'\n');
// [inferred] The tracked receipt deliberately contains only names, sizes and hashes.
writeFileSync(join(here,'corpus-hashes.json'),JSON.stringify({...manifest,entries:entries.map(({path,raw,...e})=>e)},null,2)+'\n');
for(const set of ['parity','heldout','all']) writeFileSync(join(generated,`${set}.txt`),entries.filter(e=>set==='all'||e.set===set).map(e=>`${e.path}\t${e.raw}`).join('\n')+'\n');
console.log(JSON.stringify({manifest:join(generated,'manifest.json'),entries:entries.length,parity:24,heldout:24}));
