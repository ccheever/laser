// [inferred] Parity-only report; ratio of per-file medians, equal-weight geometric means.
import { readFileSync, writeFileSync } from 'node:fs';
const paths=process.argv.slice(2);
if(paths.length<2) throw Error('supply two stage-2 session JSONL paths');
const sessions=paths.map(path=>readFileSync(path,'utf8').trim().split('\n').map(JSON.parse));
for(const [i,rows] of sessions.entries()) {
  const env=rows.find(r=>r.type==='environment');
  const done=rows.at(-1);
  if(!env.config.stage2 || env.config.rounds<9 || env.config.sets.join(',')!=='parity'
    ||done.type!=='complete'||done.failures!==0) throw Error(`incomplete/nonparity session ${paths[i]}`);
}
const hashes=new Set(sessions.map(rows=>rows[0].binary_sha256));
if(hashes.size!==1) throw Error('session executable hashes differ');
const runs=sessions.flat().filter(r=>r.type==='run');
const names=[...new Set(runs.map(r=>r.name))].sort();
const median=xs=>[...xs].sort((a,b)=>a-b)[Math.floor((xs.length-1)/2)];
const gm=xs=>Math.exp(xs.reduce((s,x)=>s+Math.log(x),0)/xs.length);
const mean=xs=>xs.reduce((a,b)=>a+b,0)/xs.length;
const summary=names.map(name=>{
  const times=Object.fromEntries([['b-simdjson',[0,1,2]],['p-stage2',[0,1,2,4,5]]].flatMap(([arm,stages])=>
    stages.map(stage=>{
      const selected=runs.filter(r=>r.name===name&&r.arm===arm&&r.stage===stage);
      if(selected.length!==sessions.reduce((n,s)=>n+s[0].config.rounds,0)||selected.some(r=>!r.valid||r.set!=='parity'))
        throw Error(`incomplete/invalid group ${name} ${arm} ${stage}`);
      return [`${arm}/${stage}`,median(selected.map(r=>r.ns_median))];
    })));
  const b2=times['b-simdjson/2'],p2=times['p-stage2/2'];
  return {name,times,grammar_ratio:times['p-stage2/4']/b2,serial_ratio:p2/b2,
    conversion_share:times['p-stage2/5']/p2,full_ratio:times['p-stage2/0']/times['b-simdjson/0'],
    projected_full:0.41+0.59*p2/b2,
    serial_sum_ratio:(times['p-stage2/4']+times['p-stage2/5'])/p2,
    simd_stage1_share:times['b-simdjson/1']/(times['b-simdjson/1']+b2)};
});
const f=n=>n.toFixed(2);
let md='[observed] Two sessions, '+sessions[0][0].config.rounds+'+ rounds each; '+runs.length+' timed invocations.\n\n';
md+='| File | Grammar / simd s2 | Serial incl. conversion / simd s2 | Conversion / serial | Scalar full / DOM | Projected full (s1=1) |\n|---|---:|---:|---:|---:|---:|\n';
for(const r of summary) md+=`| ${r.name.replace('jsonexamples/','')} | ${f(r.grammar_ratio)}× | ${f(r.serial_ratio)}× | ${f(100*r.conversion_share)}% | ${f(r.full_ratio)}× | ${f(r.projected_full)}× |\n`;
md+=`| Geometric mean | ${f(gm(summary.map(r=>r.grammar_ratio)))}× | ${f(gm(summary.map(r=>r.serial_ratio)))}× | ${f(100*mean(summary.map(r=>r.conversion_share)))}% mean | ${f(gm(summary.map(r=>r.full_ratio)))}× | ${f(gm(summary.map(r=>r.projected_full)))}× |\n\n`;
md+='[observed] Microseconds per call, median across both sessions.\n\n';
md+='| File | simd DOM | simd s1 | simd s2 | Prototype full | Scalar s1 | Grammar | Conversion | Serial | (grammar+conversion)/serial |\n|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|\n';
for(const r of summary) md+=`| ${r.name.replace('jsonexamples/','')} | ${['b-simdjson/0','b-simdjson/1','b-simdjson/2','p-stage2/0','p-stage2/1','p-stage2/4','p-stage2/5','p-stage2/2'].map(k=>f(r.times[k]/1000)).join(' | ')} | ${f(r.serial_sum_ratio)} |\n`;
const results={binary_sha256:[...hashes][0],sessions:paths,summary,
  geometric_mean_serial:gm(summary.map(r=>r.serial_ratio)),geometric_mean_grammar:gm(summary.map(r=>r.grammar_ratio)),
  geometric_mean_full:gm(summary.map(r=>r.full_ratio)),geometric_mean_projected:gm(summary.map(r=>r.projected_full)),
  mean_conversion_share:mean(summary.map(r=>r.conversion_share)),
  per_session:sessions.map((s,i)=>{
    const sums=s.filter(r=>r.type==='summary');
    const ratios=names.map(name=>sums.find(r=>r.name===name&&r.arm==='p-stage2'&&r.stage===2).ns_median/
      sums.find(r=>r.name===name&&r.arm==='b-simdjson'&&r.stage===2).ns_median);
    const loads=s.filter(r=>r.type==='run').map(r=>r.load[0]);
    return {path:paths[i],serial_geomean:gm(ratios),load1_min:Math.min(...loads),load1_max:Math.max(...loads)};
  })};
writeFileSync(paths[0]+'.analysis.json',JSON.stringify(results,null,2)+'\n');
process.stdout.write(md);
