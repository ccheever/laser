// [inferred] Interleave complete arm calls and record load before every invocation.
import { createHash } from 'node:crypto';
import { appendFileSync, existsSync, readFileSync, writeFileSync } from 'node:fs';
import { cpus, hostname, loadavg, platform, release } from 'node:os';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';

const here=dirname(fileURLToPath(import.meta.url));
const config={ bin:resolve(here,'../harness/target/release/json-harness'), rounds:9, iters:9, warmup:5,
  out:null, sets:['parity','heldout'], profile:false, routes:false, stage1:false, stage2:false, diagnostics:false, r3:false, converter:'simdjson' };
const args=process.argv.slice(2);
for(let i=0;i<args.length;i++) {
  const key=args[i];
  if(key==='--profile') { config.profile=true; config.sets=['parity']; continue; }
  if(key==='--routes') { config.routes=true; config.sets=['parity']; continue; }
  if(key==='--stage1') { config.stage1=true; config.sets=['parity']; continue; }
  if(key==='--r3') { config.r3=true; continue; }
  if(key==='--diagnostics') { config.diagnostics=true; continue; }
  if(key==='--stage2') { config.stage2=true; config.profile=true; config.sets=['parity']; continue; }
  const value=args[++i]; if(value===undefined) throw Error(`missing ${key} value`);
  if(key==='--bin') config.bin=resolve(value);
  else if(key==='--out') config.out=resolve(value);
  else if(key==='--converter') config.converter=value;
  else if(key==='--sets') config.sets=value.split(',');
  else if(['--rounds','--iters','--warmup'].includes(key)) config[key.slice(2)]=Number(value);
  else throw Error(`unknown ${key}`);
}
if(!config.out || existsSync(config.out)) throw Error('--out must name a fresh JSONL path');
for(const key of ['rounds','iters']) if(!Number.isSafeInteger(config[key])||config[key]<1) throw Error(`bad ${key}`);
if(!Number.isSafeInteger(config.warmup)||config.warmup<0) throw Error('bad warmup');
const median=values=>[...values].sort((a,b)=>a-b)[Math.floor((values.length-1)/2)];
const geomean=values=>Math.exp(values.reduce((s,x)=>s+Math.log(x),0)/values.length);
const emit=row=>appendFileSync(config.out,JSON.stringify(row)+'\n');
const hash=path=>createHash('sha256').update(readFileSync(path)).digest('hex');
const version=(cmd,args=[])=>spawnSync(cmd,args,{encoding:'utf8'}).stdout?.trim();
const manifest=JSON.parse(readFileSync(join(here,'raw/generated/manifest.json'),'utf8'));
const inputs=manifest.entries.filter(e=>config.sets.includes(e.set));
if(!inputs.length) throw Error('no matching inputs');
if(config.stage2 && config.sets.some(s=>s!=='parity') && !config.r3) throw Error('held-out stage2 requires the frozen --r3 arm');
if(config.r3 && !config.stage2) throw Error('--r3 requires --stage2');
if(config.diagnostics && !config.stage2) throw Error('--diagnostics requires --stage2');
if(!['original','rust','simdjson'].includes(config.converter)) throw Error('bad converter');
const jobs=config.r3 ? [
  ...[0,1,2].map(stage=>({arm:'b-simdjson',tier:3,stage})),
  ...['p-stage2','p-stage2-hand'].flatMap(arm=>[0,2,4,5].map(stage=>({arm,tier:3,stage,converter:config.converter}))),
  ...[0,1,2,4,5,6,7].map(stage=>({arm:'p-stage2-r3',tier:3,stage,converter:'decimal'}))
] : config.stage2 ? [
  ...[0,1,2].map(stage=>({arm:'b-simdjson',tier:3,stage})),
  ...[0,1,2,4,5].map(stage=>({arm:'p-stage2',tier:3,stage,converter:config.converter})),
  ...(config.diagnostics ? [
    ...['p-stage2-nocheck','p-stage2-hand'].flatMap(arm=>[0,2,4].map(stage=>({arm,tier:3,stage,converter:config.converter}))),
    ...['original','rust','simdjson'].filter(c=>c!==config.converter).flatMap(converter=>[0,2,5].map(stage=>({arm:'p-stage2',tier:3,stage,converter})))
  ] : [])] :
  config.routes ? [0,3].map(stage=>({arm:'b-simdjson',tier:1,stage})) :
  config.stage1 ? ['b-simdjson','d-words','d-separate'].map(arm=>({arm,tier:2,stage:0})) :
  config.profile ? ['a-rust','b-simdjson'].flatMap(arm=>[0,1,2].map(stage=>({arm,tier:3,stage}))) :
  [1,2,3].flatMap(tier=>['a-rust','b-simdjson','c-o3','c-o0',...(tier===3?['p-stage2']:[])].map(arm=>({arm,tier,stage:0})));
emit({type:'environment',timestamp:new Date().toISOString(),unofficial:true,hostname:hostname(),
  platform:platform(),release:release(),cpus:cpus().map(c=>c.model),load:loadavg(),config,
  binary_sha256:hash(config.bin),manifest_sha256:hash(join(here,'raw/generated/manifest.json')),
  rustc:version('rustc',['-Vv']),clang:version('clang',['--version']),node:process.version});
let failures=0;
const expectations=new Map();
function invoke(input,job,check,round,position) {
  const stage=['full','index','serial','ondemand','grammar','convert','leaf','leaf-empty'][job.stage];
  const argv=[check?'--check':'--bench',input.path,'--arm',job.arm,'--tier',String(job.tier),'--stage',stage];
  if(job.converter && job.converter!=='decimal') argv.push('--converter',job.converter);
  if(!check) argv.push('--iters',String(config.iters),'--warmup',String(config.warmup));
  const base={type:check?'check':'run',timestamp:new Date().toISOString(),round,position,set:input.set,
    name:input.name,input_sha256:input.sha256,load:loadavg(),...job};
  const result=spawnSync(config.bin,argv,{encoding:'utf8',maxBuffer:8*1024*1024});
  if(result.status!==0) { failures++; emit({...base,type:'failure',status:result.status,error:result.error?.message,stderr:result.stderr}); return null; }
  try {
    const row=JSON.parse(result.stdout);
    if(row.arm!==job.arm||row.tier!==job.tier||typeof row.valid!=='boolean') throw Error('bad identity/result');
    if(!check && (!['ns_median','ns_min','ns_p90'].every(k=>Number.isFinite(row[k])&&row[k]>=0)
        ||row.ns_min>row.ns_median||row.ns_median>row.ns_p90||!Number.isInteger(Math.log2(row.batch))
        ||row.batch<1||row.batch>2**20||row.iters!==config.iters||row.stage!==job.stage)) throw Error('bad measurement');
    emit({...base,...row,stderr:result.stderr}); return row;
  } catch(error) { failures++;emit({...base,type:'failure',error:String(error),stdout:result.stdout});return null; }
}
// Check the complete canonical projection once per input/arm/tier, outside timing.
for(const input of inputs) {
  for(const job of jobs.filter(j=>j.stage===0)) {
    const row=invoke(input,job,true,-1,0);if(!row) continue;
    const key=`${input.name}/${job.tier}`;
    const signature=JSON.stringify([row.valid,row.projection_bytes,row.projection_fnv64]);
    if(expectations.has(key)&&expectations.get(key)!==signature) { failures++;emit({type:'failure',error:'precheck disagreement',key,job}); }
    expectations.set(key,signature);
  }
}
if(failures) { emit({type:'complete',failures}); throw Error(`${failures} precheck failures`); }
const rows=[];
for(let round=0;round<config.rounds;round++) {
  for(let i=0;i<inputs.length;i++) {
    const input=inputs[(i+round)%inputs.length];
    for(let position=0;position<jobs.length;position++) {
      const job=jobs[(position+round+i)%jobs.length];
      const fullSignature=expectations.get(`${input.name}/${job.tier}`);
      if(config.profile && !JSON.parse(fullSignature)[0]) continue;
      const row=invoke(input,job,false,round,position);
      if(row) {
        const expectedValid=JSON.parse(fullSignature)[0];
        if(row.valid!==expectedValid) { failures++;emit({type:'failure',error:'validity changed',job,input:input.name}); }
        rows.push({...row,set:input.set,name:input.name,round});
      }
    }
  }
  console.error(`${basename(config.out)}: round ${round+1}/${config.rounds}; ${rows.length} measurements; load ${loadavg().map(x=>x.toFixed(2)).join('/')}`);
}
const summaries=[];
for(const input of inputs) {
  for(const job of jobs) {
    const group=rows.filter(r=>r.name===input.name&&r.arm===job.arm&&r.tier===job.tier&&r.stage===job.stage&&(!job.converter||r.converter===job.converter));
    if(!group.length) continue;
    if(group.length!==config.rounds) { failures++; emit({type:'failure',error:'incomplete group',input:input.name,job}); }
    const summary={type:'summary',set:input.set,name:input.name,...job,valid:group[0].valid,rounds:group.length,
      bytes:group[0].bytes,ns_median:median(group.map(r=>r.ns_median)),
      round_min:Math.min(...group.map(r=>r.ns_median)),round_max:Math.max(...group.map(r=>r.ns_median))};
    summaries.push(summary);emit(summary);
  }
}
if(config.profile) {
  for(const set of config.sets) for(const arm of config.stage2?['p-stage2','b-simdjson']:['a-rust','b-simdjson']) {
    const profiles=[];
    for(const input of inputs.filter(i=>i.set===set)) {
      const triple=[0,1,2].map(stage=>summaries.find(r=>r.name===input.name&&r.arm===arm&&r.stage===stage&&(!r.converter||r.converter===config.converter)));
      if(triple.some(r=>!r||!r.valid)) continue;
      const [full,index,serial]=triple.map(r=>r.ns_median);
      const p={type:'profile_input',set,arm,name:input.name,index_share:index/(index+serial),serial_share:serial/(index+serial),
        staged_sum_over_full:(index+serial)/full,index_over_full:index/full,serial_over_full:serial/full};
      profiles.push(p);emit(p);
    }
    emit({type:'profile_set',set,arm,files:profiles.length,mean_index_share:profiles.reduce((s,r)=>s+r.index_share,0)/profiles.length,
      min_index_share:Math.min(...profiles.map(r=>r.index_share)),max_index_share:Math.max(...profiles.map(r=>r.index_share)),
      geomean_staged_sum_over_full:geomean(profiles.map(r=>r.staged_sum_over_full))});
  }
} else if(config.routes) {
  const ratios=inputs.map(input=>{
    const pair=[0,3].map(stage=>summaries.find(r=>r.name===input.name&&r.stage===stage));
    const row={type:'route_input',name:input.name,dom_ns:pair[0].ns_median,ondemand_ns:pair[1].ns_median,
      ondemand_over_dom:pair[1].ns_median/pair[0].ns_median};emit(row);return row.ondemand_over_dom;
  });
  emit({type:'route_summary',files:ratios.length,geomean_ondemand_over_dom:geomean(ratios)});
} else {
  for(const set of config.sets) for(const tier of (config.stage1?[2]:[1,2,3]))
    for(const arm of (config.stage1?['d-words','d-separate']:['a-rust','c-o3','c-o0',...(tier===3?['p-stage2']:[])])) {
    const selected=summaries.filter(r=>r.set===set&&r.tier===tier&&r.arm===arm&&r.valid);
    const ratios=selected.map(r=>r.ns_median/summaries.find(b=>b.name===r.name&&b.tier===tier&&b.arm==='b-simdjson').ns_median);
    emit({type:'set_summary',set,tier,arm,files:selected.length,refused:inputs.filter(i=>i.set===set).length-selected.length,
      geomean_ratio_to_simdjson:ratios.length?geomean(ratios):null});
  }
}
emit({type:'complete',timestamp:new Date().toISOString(),measurements:rows.length,failures});
if(failures) process.exitCode=1;
