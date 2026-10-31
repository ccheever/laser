// [inferred] Reconstruct the round-2 ceiling and attribution from paired parity sessions.
import { readFileSync, writeFileSync } from 'node:fs';
const paths=process.argv.slice(2);
if(paths.length!==2) throw Error('supply exactly two --stage2 --diagnostics session JSONL paths');
const sessions=paths.map(p=>readFileSync(p,'utf8').trim().split('\n').map(JSON.parse));
for(const rows of sessions) {
  const c=rows[0].config,done=rows.at(-1);
  if(!c.stage2||!c.diagnostics||c.rounds!==9||c.iters!==15||c.warmup!==5||c.converter!=='simdjson'
    ||c.sets.join(',')!=='parity'||done.type!=='complete'||done.failures!==0||done.measurements!==1800)
    throw Error('incomplete or nonprotocol attribution session');
}
if(sessions[0][0].binary_sha256!==sessions[1][0].binary_sha256) throw Error('different binaries');
const runs=sessions.flat().filter(r=>r.type==='run');
const names=[...new Set(runs.map(r=>r.name))].sort();
if(names.length!==10||runs.some(r=>r.set!=='parity'||!r.valid)) throw Error('invalid parity runs');
const median=xs=>[...xs].sort((a,b)=>a-b)[Math.floor((xs.length-1)/2)];
const gm=xs=>Math.exp(xs.reduce((s,x)=>s+Math.log(x),0)/xs.length);
const mean=xs=>xs.reduce((s,x)=>s+x,0)/xs.length;
const summary=names.map(name=>{
  const selected=(arm,stage,converter='simdjson')=>runs.filter(r=>r.name===name&&r.arm===arm&&r.stage===stage
    &&(arm==='b-simdjson'||r.converter===converter));
  const t=(arm,stage,converter)=>{
    const rs=selected(arm,stage,converter);
    if(rs.length!==18) throw Error(`incomplete ${name} ${arm} ${stage} ${converter}`);
    return median(rs.map(r=>r.ns_median));
  };
  const b=t('b-simdjson',2),g=t('p-stage2',4),u=t('p-stage2-nocheck',4),h=t('p-stage2-hand',4);
  const serial=t('p-stage2',2),converters=Object.fromEntries(['original','rust','simdjson'].map(c=>[c,t('p-stage2',5,c)]));
  const originalSerial=t('p-stage2',2,'original');
  const contributions={algorithm:h/b-1,remaining_producer_and_integer_checks:(u-h)/b,
    bounds_and_loop_checks:(g-u)/b,fast_conversion:converters.simdjson/b,
    original_wrapper_excess:(converters.original-converters.simdjson)/b};
  const stats=selected('p-stage2',5)[0].number_stats;
  if(!stats||selected('p-stage2',5).some(r=>JSON.stringify(r.number_stats)!==JSON.stringify(stats))) throw Error('number statistics changed');
  return {name,simd_s2_ns:b,grammar_ns:g,nocheck_ns:u,hand_ns:h,serial_ns:serial,converters,stats,
    grammar_ratio:g/b,serial_ratio:serial/b,original_serial_ratio:originalSerial/b,
    no_checks_grammar_ratio:u/b,checks_speedup:g/u,hand_grammar_ratio:h/b,
    hand_serial_ratio:t('p-stage2-hand',2)/b,nocheck_serial_ratio:t('p-stage2-nocheck',2)/b,
    conversion_share:converters.simdjson/serial,projected_s1_1:0.41+0.59*serial/b,
    projected_s1_142:0.41*1.42+0.59*serial/b,serial_sum_ratio:(g+converters.simdjson)/serial,
    original_sum_ratio:(g+converters.original)/originalSerial,contributions};
});
const result={binary_sha256:sessions[0][0].binary_sha256,sessions:paths,summary,
  geometric_means:Object.fromEntries(['grammar_ratio','serial_ratio','original_serial_ratio','no_checks_grammar_ratio',
    'checks_speedup','hand_grammar_ratio','hand_serial_ratio','nocheck_serial_ratio','projected_s1_1','projected_s1_142']
    .map(k=>[k,gm(summary.map(r=>r[k]))])),mean_conversion_share:mean(summary.map(r=>r.conversion_share)),
  per_session:sessions.map((rows,i)=>{
    const rs=rows.filter(r=>r.type==='run');
    const ratios=names.map(name=>{
      const a=median(rs.filter(r=>r.name===name&&r.arm==='p-stage2'&&r.stage===2&&r.converter==='simdjson').map(r=>r.ns_median));
      const b=median(rs.filter(r=>r.name===name&&r.arm==='b-simdjson'&&r.stage===2).map(r=>r.ns_median));
      return a/b;
    });
    return {path:paths[i],start:rows[0].timestamp,end:rows.at(-1).timestamp,
      load1_min:Math.min(...rs.map(r=>r.load[0])),load1_max:Math.max(...rs.map(r=>r.load[0])),serial_geomean:gm(ratios)};
  })};
writeFileSync(paths[0]+'.analysis.json',JSON.stringify(result,null,2)+'\n');
const f=x=>x.toFixed(2),file=r=>r.name.replace('jsonexamples/','').replace('.json','');
const table=(headers,rows)=>'| '+headers.join(' | ')+' |\n|'+headers.map((h,i)=>i?'---:':'---').join('|')+'|\n'+rows.map(r=>'| '+r.join(' | ')+' |\n').join('');
console.log('[observed] Final ceiling, with the separate simdjson 5.0.4 host conversion pass.\n');
console.log(table(['File','Grammar / simd s2','Serial / simd s2','Conversion / serial','Projected (s1=1)','Projected (s1=1.42)'],
  [...summary.map(r=>[file(r),f(r.grammar_ratio)+'×',f(r.serial_ratio)+'×',f(r.conversion_share*100)+'%',f(r.projected_s1_1)+'×',f(r.projected_s1_142)+'×']),
  ['Geometric mean',f(result.geometric_means.grammar_ratio)+'×',f(result.geometric_means.serial_ratio)+'×',f(result.mean_conversion_share*100)+'% mean',f(result.geometric_means.projected_s1_1)+'×',f(result.geometric_means.projected_s1_142)+'×']]));
console.log('[observed] Attribution: grammar ratios and measured serial ratios with fast conversion.\n');
console.log(table(['File','Checked grammar','No bounds/loop checks','Check speedup','Hand grammar','Hand serial incl. conversion'],
  [...summary.map(r=>[file(r),f(r.grammar_ratio)+'×',f(r.no_checks_grammar_ratio)+'×',f(r.checks_speedup)+'×',f(r.hand_grammar_ratio)+'×',f(r.hand_serial_ratio)+'×']),
  ['Geometric mean',...['grammar_ratio','no_checks_grammar_ratio','checks_speedup','hand_grammar_ratio','hand_serial_ratio'].map(k=>f(result.geometric_means[k])+'×')]]));
console.log('[observed] Conversion-only microseconds per pass and numeric counts.\n');
console.log(table(['File','Numbers (floats)','Original','Streamlined Rust','simdjson host pass','Normalization candidates'],
  summary.map(r=>[file(r),`${r.stats.numbers} (${r.stats.floats})`,...['original','rust','simdjson'].map(c=>f(r.converters[c]/1000)),r.stats.normalization_candidates])));
console.log('[observed] Absolute final timings, microseconds per call.\n');
console.log(table(['File','simd s2','Grammar','Fast conversion','Serial','(grammar+conversion)/serial'],
  summary.map(r=>[file(r),...[r.simd_s2_ns,r.grammar_ns,r.converters.simdjson,r.serial_ns].map(t=>f(t/1000)),f(r.serial_sum_ratio)])));
console.log('[inferred] Additive attribution, in multiples of simd s2 above a 1× base. Producer remainder also includes integer checks and C expression shape.\n');
console.log(table(['File','Hand algorithm above 1×','Producer remainder','Bounds/loop checks','Fast conversion','Original wrapper excess','Reconstructed original'],
  summary.map(r=>[file(r),...Object.values(r.contributions).map(f),f(1+Object.values(r.contributions).reduce((s,x)=>s+x,0))])));
