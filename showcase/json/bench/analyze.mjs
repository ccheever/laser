// [inferred] Read-only aggregation of complete interleaved sessions; no dataset contents are opened.
import { readFileSync } from 'node:fs';
import { basename } from 'node:path';
const paths=process.argv.slice(2);
if(!paths.length) throw Error('usage: node analyze.mjs RECORD.jsonl ...');
const median=v=>[...v].sort((a,b)=>a-b)[Math.floor((v.length-1)/2)];
const geo=v=>Math.exp(v.reduce((s,x)=>s+Math.log(x),0)/v.length);
const fmt=x=>x.toFixed(3);
console.log('[observed] Unofficial Studio B recordings. Ratios are time relative to simdjson; larger is slower. Each file has equal geometric-mean weight. Invalid documents are excluded from full-parse ratios.\n');
for(const path of paths) {
  const rows=readFileSync(path,'utf8').trim().split('\n').map(s=>JSON.parse(s));
  const completed=rows.filter(r=>r.type==='complete');
  if(completed.length!==1||completed[0].failures!==0) throw Error(`incomplete/failed ${path}`);
  const environment=rows[0];
  const runs=rows.filter(r=>r.type==='run');
  const loads=runs.map(r=>r.load[0]);
  console.log(`[observed] ${basename(path)}: ${environment.timestamp} to ${completed[0].timestamp}; ${runs.length} measurements; one-minute load ${Math.min(...loads).toFixed(2)}–${Math.max(...loads).toFixed(2)} (median ${median(loads).toFixed(2)}). Binary SHA-256 \`${environment.binary_sha256}\`.\n`);
  if(environment.config.profile) {
    console.log('| Arm | Mean indexing share | Mean serial share | Per-file indexing range | Stage sum / full | Round indexing-share range |\n|---|---:|---:|---:|---:|---:|');
    for(const arm of ['a-rust','b-simdjson']) {
      const summary=rows.find(r=>r.type==='profile_set'&&r.arm===arm);
      const roundShares=[];
      for(let round=0;round<environment.config.rounds;round++) {
        const indexes=runs.filter(r=>r.arm===arm&&r.stage===1&&r.round===round);
        roundShares.push(indexes.reduce((s,r)=>{
          const serial=runs.find(x=>x.arm===arm&&x.stage===2&&x.round===round&&x.name===r.name);
          return s+r.ns_median/(r.ns_median+serial.ns_median);
        },0)/indexes.length);
      }
      const pct=x=>(100*x).toFixed(2)+'%';
      console.log(`| ${arm} | ${pct(summary.mean_index_share)} | ${pct(1-summary.mean_index_share)} | ${pct(summary.min_index_share)}–${pct(summary.max_index_share)} | ${fmt(summary.geomean_staged_sum_over_full)} | ${pct(Math.min(...roundShares))}–${pct(Math.max(...roundShares))} |`);
    }
    console.log('');
    continue;
  }
  if(environment.config.routes) {
    const row=rows.find(r=>r.type==='route_summary');
    console.log(`[observed] On-Demand candidate / eager DOM: ${fmt(row.geomean_ondemand_over_dom)}× geometric mean on ${row.files} valid parity files. The candidate is not a correct full validator; see candidate-disagreements.json.\n`);
    continue;
  }
  if(environment.config.stage1) {
    const summaries=rows.filter(r=>r.type==='summary');
    console.log('| File | simdjson µs | Folded / simdjson | Separate / simdjson |\n|---|---:|---:|---:|');
    for(const base of summaries.filter(r=>r.arm==='b-simdjson')) {
      const ratios=['d-words','d-separate'].map(arm=>
        summaries.find(r=>r.name===base.name&&r.arm===arm).ns_median/base.ns_median);
      console.log(`| ${basename(base.name)} | ${fmt(base.ns_median/1000)} | ${ratios.map(r=>fmt(r)+'×').join(' | ')} |`);
    }
    console.log('\n| Arm | Parity geometric mean | Per-round geometric-mean range |\n|---|---:|---:|');
    for(const arm of ['d-words','d-separate']) {
      const roundRatios=[];
      for(let round=0;round<environment.config.rounds;round++) {
        const group=runs.filter(r=>r.arm===arm&&r.round===round&&r.valid);
        roundRatios.push(geo(group.map(r=>r.ns_median/
          runs.find(b=>b.arm==='b-simdjson'&&b.name===r.name&&b.round===round).ns_median)));
      }
      const summary=rows.find(r=>r.type==='set_summary'&&r.arm===arm);
      console.log(`| ${arm} | ${fmt(summary.geomean_ratio_to_simdjson)}× | ${fmt(Math.min(...roundRatios))}–${fmt(Math.max(...roundRatios))}× |`);
    }
    console.log('');
    continue;
  }
  console.log('| Set | Tier | Files accepted / refused | (a) Rust | (c) O3 | (c) O0 | O0 / O3 |\n|---|---|---:|---:|---:|---:|---:|');
  for(const set of environment.config.sets) for(const tier of [1,2,3]) {
    const triplet=['a-rust','c-o3','c-o0'].map(arm=>rows.find(r=>r.type==='set_summary'&&r.set===set&&r.tier===tier&&r.arm===arm));
    const [a,c3,c0]=triplet;
    console.log(`| ${set} | ${tier} | ${a.files} / ${a.refused} | ${fmt(a.geomean_ratio_to_simdjson)}× | ${fmt(c3.geomean_ratio_to_simdjson)}× | ${fmt(c0.geomean_ratio_to_simdjson)}× | ${fmt(c0.geomean_ratio_to_simdjson/c3.geomean_ratio_to_simdjson)}× |`);
  }
  console.log('\n| Set / tier | Rust round-ratio range | C O3 round-ratio range | C O0 round-ratio range |\n|---|---:|---:|---:|');
  for(const set of environment.config.sets) for(const tier of [1,2,3]) {
    const ranges=['a-rust','c-o3','c-o0'].map(arm=>{
      const ratios=[];
      for(let round=0;round<environment.config.rounds;round++) {
        const group=runs.filter(r=>r.set===set&&r.tier===tier&&r.arm===arm&&r.round===round&&r.valid);
        ratios.push(geo(group.map(r=>r.ns_median/runs.find(b=>b.name===r.name&&b.tier===tier&&b.arm==='b-simdjson'&&b.round===round).ns_median)));
      }
      return `${fmt(Math.min(...ratios))}–${fmt(Math.max(...ratios))}×`;
    });
    console.log(`| ${set} / ${tier} | ${ranges.join(' | ')} |`);
  }
  console.log('');
}
