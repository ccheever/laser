// [inferred] Reconstruct J6's fixed gate and per-file hybrid projections; no pooled stage shares.
import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
const here=dirname(fileURLToPath(import.meta.url));
const paths=process.argv.slice(2);
if(paths.length!==3) throw Error('supply two parity sessions and the single held-out session');
const read=p=>readFileSync(p,'utf8').trim().split('\n').map(JSON.parse);
const sessions=paths.map(read);
const median=xs=>[...xs].sort((a,b)=>a-b)[Math.floor((xs.length-1)/2)];
const gm=xs=>Math.exp(xs.reduce((s,x)=>s+Math.log(x),0)/xs.length);
for(const [i,rows] of sessions.entries()) {
  const c=rows[0].config,done=rows.at(-1);
  if(!c.stage2||!c.r3||c.rounds!==9||c.iters!==15||c.warmup!==5||c.converter!=='simdjson'
    ||c.sets.join(',')!==(i===2?'heldout':'parity')||done.type!=='complete'||done.failures!==0)
    throw Error('incomplete or nonprotocol session');
  if(rows.some(r=>r.type==='failure')) throw Error('measurement/precheck failure');
  if(rows[0].binary_sha256!==sessions[0][0].binary_sha256) throw Error('different binaries');
  if(rows[0].manifest_sha256!==sessions[0][0].manifest_sha256) throw Error('different input manifests');
  const checks=rows.filter(r=>r.type==='check'&&r.arm==='p-stage2-r3');
  const files=checks.filter(r=>r.valid).length;
  if(done.measurements!==files*9*18) throw Error('incomplete run count');
  if(i<2 && (files!==10||checks.length!==10)) throw Error('not the ten parity files');
}
const s1=JSON.parse(readFileSync(resolve(here,'stage1-results.json'),'utf8'));
const stage1Ratio=name=>gm(s1.sessions.map(s=>s.inputs.find(r=>r.name===name)['d-words_ratio']));
function summarize(rows,roundCount,project) {
  const runs=rows.filter(r=>r.type==='run');
  const names=[...new Set(runs.map(r=>r.name))].sort();
  return names.map(name=>{
    const t=(arm,stage)=>{
      const xs=runs.filter(r=>r.name===name&&r.arm===arm&&r.stage===stage);
      if(xs.length!==roundCount) throw Error(`incomplete ${name} ${arm} ${stage}`);
      if(xs.some(r=>!r.valid)) throw Error('refused staged measurement');
      return median(xs.map(r=>r.ns_median));
    };
    const b1=t('b-simdjson',1),b2=t('b-simdjson',2),serial=t('p-stage2-r3',2);
    const grammar=t('p-stage2-r3',4),convert=t('p-stage2-r3',5);
    const leafReplay=t('p-stage2-r3',6),emptyReplay=t('p-stage2-r3',7);
    // [inferred] Replay-minus-empty estimates leaf body cost; residual includes call/loop overhead.
    const leaf=Math.min(grammar,Math.max(0,leafReplay-emptyReplay));
    const fragment=Math.max(0,serial-convert-leaf);
    const alpha=b1/(b1+b2);
    const row={name,simd_s1_ns:b1,simd_s2_ns:b2,simd_full_ns:t('b-simdjson',0),
      grammar_ns:grammar,conversion_ns:convert,serial_ns:serial,
      leaf_replay_ns:leafReplay,leaf_empty_ns:emptyReplay,leaf_estimate_ns:leaf,
      fragment_residual_ns:fragment,fragment_share:fragment/serial,
      grammar_ratio:grammar/b2,conversion_ratio:convert/b2,serial_ratio:serial/b2,
      sum_over_serial:(grammar+convert)/serial,conversion_share:convert/serial,
      r2_checked_ratio:t('p-stage2',2)/b2,r2_hand_ratio:t('p-stage2-hand',2)/b2,
      r2_checked_grammar_ratio:t('p-stage2',4)/b2,r2_hand_grammar_ratio:t('p-stage2-hand',4)/b2,
      scalar_index_full_ratio:t('p-stage2-r3',0)/t('b-simdjson',0),
      simd_stage1_share:alpha,
      stats:runs.find(r=>r.name===name&&r.arm==='p-stage2-r3'&&r.stage===5).number_stats};
    if(project) {
      row.stage1_ratio=stage1Ratio(name);
      for(const tax of [1,1.45]) row[`projected_${tax}`]=alpha*row.stage1_ratio
        +(1-alpha)*(serial+(tax-1)*fragment)/b2;
    }
    return row;
  });
}
const parity=summarize(sessions[0].concat(sessions[1]),18,true);
const heldout=summarize(sessions[2],9,false);
const means=rows=>Object.fromEntries(['grammar_ratio','conversion_ratio','serial_ratio','r2_checked_ratio','r2_hand_ratio',
  'scalar_index_full_ratio',...(rows===parity?['projected_1','projected_1.45']:[])].map(k=>[k,gm(rows.map(r=>r[k]))]));
// [inferred] Conditional target: leaves/conversion fixed, one uniform factor on fragment residuals.
let lo=0,hi=1;
for(let i=0;i<80;i++) {
  const mid=(lo+hi)/2;
  const ratio=gm(parity.map(r=>(r.conversion_ns+r.leaf_estimate_ns+mid*r.fragment_residual_ns)/r.simd_s2_ns));
  if(ratio<=1.3) lo=mid; else hi=mid;
}
const result={status:'unverified; unofficial Studio B; J6 frozen gate',binary_sha256:sessions[0][0].binary_sha256,
  sessions:paths,parity,heldout,parity_geometric_means:means(parity),heldout_geometric_means:means(heldout),
  verdict:gm(parity.map(r=>r.serial_ratio))<=1.3?'PASS':'MISS',gate:1.3,
  conditional_fragment_factor_for_gate:lo,
  heldout_refusals:sessions[2].filter(r=>r.type==='check'&&r.arm==='p-stage2-r3'&&!r.valid).map(r=>r.name),
  per_session:sessions.map((rows,i)=>({path:paths[i],start:rows[0].timestamp,end:rows.at(-1).timestamp,
    load1_min:Math.min(...rows.filter(r=>r.type==='run').map(r=>r.load[0])),
    load1_max:Math.max(...rows.filter(r=>r.type==='run').map(r=>r.load[0])),
    measurements:rows.at(-1).measurements,
    serial_geomean:gm(summarize(rows,9,i<2).map(r=>r.serial_ratio))}))};
writeFileSync(paths[0]+'.analysis.json',JSON.stringify(result,null,2)+'\n');
const f=x=>x.toFixed(3),us=x=>(x/1000).toFixed(2),name=r=>r.name.replace(/^jsonexamples\//,'').replace(/\.json$/,'');
const table=(headers,rows)=>'| '+headers.join(' | ')+' |\n|'+headers.map((_,i)=>i?'---:':'---').join('|')+'|\n'+rows.map(r=>'| '+r.join(' | ')+' |\n').join('');
console.log('[observed] Serial stage, conversions included.\n');
console.log(table(['File','simd s2 µs','Grammar µs','Host µs','Serial µs','R3 / simd s2','R2 checked','R2 hand'],
  parity.map(r=>[name(r),...['simd_s2_ns','grammar_ns','conversion_ns','serial_ns'].map(k=>us(r[k])),
    ...['serial_ratio','r2_checked_ratio','r2_hand_ratio'].map(k=>f(r[k])+'×')])));
console.log('[inferred] Hybrid projection: per-file stage split, frozen stage-1 ratio; tax only on fragment residual.\n');
console.log(table(['File','simd s1 share','Measured s1 ratio','Leaf µs (replay − empty)','Fragment share','Tax 1.0','Tax 1.45'],
  parity.map(r=>[name(r),(r.simd_stage1_share*100).toFixed(2)+'%',f(r.stage1_ratio)+'×',us(r.leaf_estimate_ns),
    (r.fragment_share*100).toFixed(2)+'%',f(r.projected_1)+'×',f(r['projected_1.45'])+'×'])));
console.log('[observed] Held out: one session after freeze, accepted inputs only.\n');
console.log(table(['File','simd s2 µs','Grammar µs','Host µs','Serial µs','Serial ratio'],
  heldout.map(r=>[name(r),...['simd_s2_ns','grammar_ns','conversion_ns','serial_ns'].map(k=>us(r[k])),f(r.serial_ratio)+'×'])));
console.log(JSON.stringify({verdict:result.verdict,parity:result.parity_geometric_means,heldout:result.heldout_geometric_means,
  sessions:result.per_session,heldout_refusals:result.heldout_refusals,conditional_fragment_factor_for_gate:lo},null,2));
