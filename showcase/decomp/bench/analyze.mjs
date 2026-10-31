// [inferred] Equal file/setting weights, median across rounds, then geometric means.
import {readFileSync,writeFileSync} from 'node:fs';
const files=process.argv.slice(2);
if(!files.length) throw Error('usage: node analyze.mjs SESSION.jsonl [...]');
const median=v=>[...v].sort((a,b)=>a-b)[Math.floor((v.length-1)/2)];
const gm=v=>Math.exp(v.reduce((s,x)=>s+Math.log(x),0)/v.length);
for(const path of files) {
  const lines=readFileSync(path,'utf8').trim().split('\n').map(x=>JSON.parse(x));
  if(!lines.some(r=>r.type==='complete'&&r.failures===0)) throw Error(`${path} incomplete`);
  const rows=lines.filter(r=>r.type==='summary');
  const env=lines.find(r=>r.type==='environment');
  const profile=env.config.profile;
  const result={session:path,environment:env,loads:{min:Math.min(...lines.filter(r=>r.load).map(r=>r.load[0])),max:Math.max(...lines.filter(r=>r.load).map(r=>r.load[0]))},tables:[]};
  if(!profile) {
    for(const set of ['parity','heldout']) for(const level of ['fast','hc9']) for(const block of ['all','64k','whole']) {
      const group=rows.filter(r=>r.set===set&&r.level===level&&(block==='all'||r.block===block));
      if(!group.length) continue;
      for(const arm of ['a-rust','b-safe','b-strict','b-fast','c-o3','c-o0']) {
        const selected=group.filter(r=>r.arm===arm);
        const ratios=selected.map(r=>r.ns_median/group.find(b=>b.arm==='b-safe'&&b.name===r.name).ns_median);
        result.tables.push({set,level,block,arm,files:selected.length,ratio:gm(ratios),gb_s:gm(selected.map(r=>r.bytes/r.ns_median)),round_span_median:median(selected.map(r=>r.round_max/r.round_min))});
      }
    }
  } else {
    result.profiles=[];result.slack=[];result.exact_copy=[];
    const pop=m=>m.toString(2).replaceAll('0','').length;
    for(const name of [...new Set(rows.map(r=>r.name))]) {
      const group=rows.filter(r=>r.name===name);
      result.exact_copy.push({name,level:group[0].level,block:group[0].block,exact_over_wild:group.find(r=>r.arm==='b-exact-copy').ns_median/group.find(r=>r.arm==='b-safe'&&r.extra_cap===0).ns_median});
      for(const prefix of ['a','b']) {
        const t=Array.from({length:8},(_,m)=>group.find(r=>r.arm===`${prefix}-mask${m}`).ns_median);
        const full=group.find(r=>r.arm===(prefix==='a'?'a-rust':'b-safe')&&r.extra_cap===0).ns_median;
        const shares=[0,1,2].map(bit=>{
          let value=0;
          for(let mask=0;mask<8;mask++) if(!(mask&(1<<bit))) {
            const n=pop(mask),weight=n===1?1/6:1/3;
            value+=weight*(t[mask|(1<<bit)]-t[mask]);
          }
          return value/t[7];
        });
        result.profiles.push({name,prefix,set:group[0].set,level:group[0].level,block:group[0].block,parse:t[0]/t[7],literal:shares[0],small:shares[1],large:shares[2],sum:(t[0]/t[7])+shares.reduce((a,b)=>a+b,0),transformed_full_over_original:t[7]/full,
          raw_ablations:t.map(x=>x/full),round_spans:Array.from({length:8},(_,m)=>{const r=group.find(r=>r.arm===`${prefix}-mask${m}`);return r.round_max/r.round_min;})});
        const padded=group.find(r=>r.arm===(prefix==='a'?'a-rust':'b-safe')&&r.extra_cap===64);
        result.slack.push({name,prefix,level:group[0].level,block:group[0].block,extra_capacity_over_exact:padded.ns_median/full});
      }
    }
    result.profile_summary=[];
    const mean=v=>v.reduce((a,b)=>a+b,0)/v.length;
    for(const prefix of ['a','b']) for(const level of ['fast','hc9']) for(const block of ['all','64k','whole']) {
      const g=result.profiles.filter(r=>r.prefix===prefix&&r.level===level&&(block==='all'||r.block===block));
      result.profile_summary.push({prefix,level,block,files:g.length,...Object.fromEntries(['parse','literal','small','large'].map(k=>[k,mean(g.map(r=>r[k]))])),
        transformed_full_over_original:gm(g.map(r=>r.transformed_full_over_original)),median_round_span:median(g.flatMap(r=>r.round_spans))});
    }
  }
  writeFileSync(`${path}.analysis.json`,JSON.stringify(result,null,2)+'\n');
  console.log(JSON.stringify({session:path,loads:result.loads,tables:profile?result.profile_summary:result.tables.filter(r=>r.block==='all')}));
}
