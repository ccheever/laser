#!/usr/bin/env python3
"""Coverage of the immutable selection, with no double counting of nested loops."""
import gzip,json
from pathlib import Path
import summarize as S
P=Path(__file__).resolve().parent
frozen=json.loads((P/'frozen-loops.json').read_text())['loops']
classes=json.loads((P/'classifications.json').read_text())
rows={}
for name in S.NAMES:
    stats=json.loads((S.OUT/(name+'.counts.json')).read_text())
    row={'total_cpu_us':stats['cpu_us'],'first_party_leaf_us':stats['direct_first_party_us'],
         'strict_innermost_first_party_us':stats['self_categories_us'].get('first-party',0),
         'listed_self_us':sum(c['workloads'].get(name,{}).get('self_us',0) for c in frozen),
         'bulk_looking_self_us':sum(c['workloads'].get(name,{}).get('self_us',0) for c in frozen if classes[c['id']]['bulk_looking']),
         'simple_bulk_self_us':sum(c['workloads'].get(name,{}).get('self_us',0) for c in frozen if classes[c['id']]['bulk_looking'] and classes[c['id']]['class']!='needs transition composition'),
         'listed_inclusive_union_us':0,'line_zero_first_party_leaf_us':0}
    p=json.load(gzip.open(S.OUT/(name+'.json.gz')))
    saved=json.load(gzip.open(S.OUT/(name+'.frames.json.gz')))
    threads=list(zip([t for t in p['threads'] if t['samples']['length']],[x['frames'] for x in saved]))
    for cpu,physical in S.samples(threads):
        seen=False
        for fs in physical:
            for fn,file,line in fs:
                if S.category(fn,file)=='first-party' and any(c['file']==S.short(file) and c['start']<=line<=c['end'] for c in frozen):seen=True
        if seen:row['listed_inclusive_union_us']+=cpu
        for fn,file,line in physical[0]:
            if S.category(fn,file)=='first-party':
                if line==0:row['line_zero_first_party_leaf_us']+=cpu
                break
    rows[name]=row
rows['pooled']={key:sum(row[key] for row in rows.values()) for key in next(iter(rows.values()))}
for row in rows.values():
    for key in ['listed_self','bulk_looking_self','simple_bulk_self']:
        row[key+'_percent_first_party']=100*row[key+'_us']/row['first_party_leaf_us']
        row[key+'_percent_total']=100*row[key+'_us']/row['total_cpu_us']
    row['listed_inclusive_union_percent_total']=100*row['listed_inclusive_union_us']/row['total_cpu_us']
(P/'coverage.json').write_text(json.dumps(rows,indent=2)+'\n')
for name,row in rows.items():
    print(name,'FP seconds',round(row['first_party_leaf_us']/1e6,3),'listed/FP',round(row['listed_self_percent_first_party'],2),'bulk/FP',round(row['bulk_looking_self_percent_first_party'],2),'simple/FP',round(row['simple_bulk_self_percent_first_party'],2),'listed/total',round(row['listed_self_percent_total'],2),'bulk/total',round(row['bulk_looking_self_percent_total'],2),'incl union',round(row['listed_inclusive_union_percent_total'],2),'zero',round(row['line_zero_first_party_leaf_us']/1e6,3))
