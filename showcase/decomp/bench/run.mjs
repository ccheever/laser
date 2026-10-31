// [inferred] Offline Studio B recording. Arm and input order rotate on every round.
import {createHash} from 'node:crypto';
import {appendFileSync,existsSync,readFileSync} from 'node:fs';
import {hostname,loadavg,cpus,release} from 'node:os';
import {dirname,resolve,join,basename} from 'node:path';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
const here=dirname(fileURLToPath(import.meta.url));
const cfg={bin:resolve(here,'../harness/target/release/decomp-harness'),out:null,rounds:9,iters:3,warmup:1,sets:['parity','heldout'],profile:false,arms:null};
for(let i=2;i<process.argv.length;i++) {
  const k=process.argv[i];
  if(k==='--profile') {cfg.profile=true;cfg.sets=['parity'];continue;}
  const v=process.argv[++i]; if(v===undefined) throw Error(`missing ${k} value`);
  if(k==='--bin'||k==='--out') cfg[k.slice(2)]=resolve(v);
  else if(k==='--sets') cfg.sets=v.split(',');
  else if(k==='--arms') cfg.arms=v.split(',');
  else if(['--rounds','--iters','--warmup'].includes(k)) cfg[k.slice(2)]=Number(v);
  else throw Error(`unknown ${k}`);
}
if(!cfg.out||existsSync(cfg.out)) throw Error('--out must name a fresh file');
for(const key of ['rounds','iters','warmup']) if(!Number.isSafeInteger(cfg[key])||cfg[key]<(key==='warmup'?0:1)) throw Error(`bad ${key}`);
if(cfg.profile && cfg.sets.some(s=>s!=='parity')) throw Error('profiling is parity-only');
const manifestPath=join(here,'raw/generated/manifest.json');
const manifest=JSON.parse(readFileSync(manifestPath));
const inputs=manifest.entries.filter(e=>cfg.sets.includes(e.set));
if(!inputs.length) throw Error('no inputs');
const jobs=cfg.profile ? [
  ...['a','b'].flatMap(a=>Array.from({length:8},(_,m)=>({arm:`${a}-mask${m}`,extra:0}))),
  {arm:'a-rust',extra:0},{arm:'b-safe',extra:0},{arm:'b-safe',extra:64},{arm:'a-rust',extra:64},{arm:'b-exact-copy',extra:0}
] : (cfg.arms ?? ['a-rust','b-safe','b-strict','b-fast','c-o3','c-o0','d-words']).map(arm=>({arm,extra:0}));
const emit=x=>appendFileSync(cfg.out,JSON.stringify(x)+'\n');
const sha=p=>createHash('sha256').update(readFileSync(p)).digest('hex');
const version=(cmd,args)=>spawnSync(cmd,args,{encoding:'utf8'}).stdout?.trim();
emit({type:'environment',timestamp:new Date().toISOString(),unofficial:true,hostname:hostname(),release:release(),cpus:cpus().map(c=>c.model),load:loadavg(),config:cfg,
 binary_sha256:sha(cfg.bin),manifest_sha256:sha(manifestPath),rustc:version('rustc',['-Vv']),clang:version('clang',['--version']),node:process.version});
const rows=[];
function invoke(input,job,check,round,position) {
  const argv=[check?'--check':'--bench',input.path,'--arm',job.arm,'--extra-cap',String(job.extra)];
  if(check) argv.push('--raw',input.raw);
  else argv.push('--iters',String(cfg.iters),'--warmup',String(cfg.warmup));
  const base={type:check?'check':'run',timestamp:new Date().toISOString(),round,position,set:input.set,name:input.name,file:input.file,level:input.level,block:input.block,
    input_sha256:input.sha256,load:loadavg()};
  const result=spawnSync(cfg.bin,argv,{encoding:'utf8',maxBuffer:8*1024*1024});
  if(result.status!==0) {emit({...base,type:'failure',status:result.status,stderr:result.stderr,error:result.error?.message});throw Error(`${input.name}/${job.arm} failed`);}
  const row=JSON.parse(result.stdout);
  if(row.arm!==job.arm||row.bytes!==input.bytes||(!check&&(!Number.isFinite(row.ns_median)||row.ns_median<=0))) throw Error('invalid result');
  emit({...base,...row,stderr:result.stderr});
  return {...base,...row};
}
// [inferred] Full bytes versus the source corpus are checked outside all timings.
for(const input of inputs) for(const job of jobs) if(!cfg.profile || ['a-mask7','b-mask7','a-rust','b-safe','b-exact-copy'].includes(job.arm)) invoke(input,job,true,-1,0);
for(let round=0;round<cfg.rounds;round++) {
  for(let i=0;i<inputs.length;i++) {
    const input=inputs[(i+round)%inputs.length];
    for(let position=0;position<jobs.length;position++) {
      const job=jobs[(position+i+round)%jobs.length];
      rows.push(invoke(input,job,false,round,position));
    }
  }
  console.error(`${basename(cfg.out)} round ${round+1}/${cfg.rounds}: ${rows.length} measurements, load ${loadavg().map(x=>x.toFixed(2)).join('/')}`);
}
const median=v=>[...v].sort((a,b)=>a-b)[Math.floor((v.length-1)/2)];
for(const input of inputs) for(const job of jobs) {
  const selected=rows.filter(r=>r.name===input.name&&r.arm===job.arm&&r.extra_cap===job.extra);
  if(selected.length!==cfg.rounds) throw Error('incomplete group');
  emit({type:'summary',set:input.set,name:input.name,file:input.file,level:input.level,block:input.block,arm:job.arm,extra_cap:job.extra,bytes:input.bytes,rounds:selected.length,
    ns_median:median(selected.map(r=>r.ns_median)),round_min:Math.min(...selected.map(r=>r.ns_median)),round_max:Math.max(...selected.map(r=>r.ns_median))});
}
emit({type:'complete',timestamp:new Date().toISOString(),measurements:rows.length,failures:0});
