#!/usr/bin/env python3
"""Summarize the two shape sessions and generate tables under ignored raw/.

@ref LLP 0002.003#118-s4-the-route — preserve timing and instruction evidence.
"""
import hashlib,json,re,statistics
from pathlib import Path
raw=Path(__file__).resolve().parent / "raw"
shapes=['emit-flat','ident-table','inline','scan-locals','all','all-no-inline']
names=['arm-b','arm-c','arm-d-proved','combined','postopt','postopt-s1']+[f'shape-{s}-{l}' for s in shapes for l in ['base','combined','postopt']]
results={n:{} for n in names}
verified=json.loads((raw/'shape-verify-equal.json').read_text())
for session in [1,2]:
 rows=[json.loads(l)for l in(raw/f'shape-timing-{session}.jsonl').read_text().splitlines()]
 assert len(rows)==216
 grouped={n:[]for n in names}
 for r in rows:
  assert 'error' not in r and r['official'] is False and r['batch']==1
  assert (r['bytes'],r['bytes_consumed'],r['tokens'],r['refusals'])==(1451061,1451061,259741,0)
  n=Path(r['binary']).name
  assert verified[n]==hashlib.sha256((raw/'bins'/n).read_bytes()).hexdigest()
  grouped[n].append(r)
 b=statistics.median(r['ns_median']/1e6 for r in grouped['arm-b'])
 for n,rs in grouped.items():
  assert len(rs)==9
  times=[r['ns_median']/1e6for r in rs]
  results[n][str(session)]={'median_ms':statistics.median(times),'min_ms':min(times),'max_ms':max(times),'ratio_b':statistics.median(times)/b}
  if 'audit_stderr' in rs[0]:
   m=re.search(r'imageSha256=([a-f0-9]{64})',rs[0]['audit_stderr'])
   if m:
    results[n]['image_sha256']=m[1]
    for row in rs:
     assert re.search(r'imageSha256=([a-f0-9]{64})',row['audit_stderr'])[1]==m[1]
     assert re.search(r'executableSha256=([a-f0-9]{64})',row['audit_stderr'])[1]==verified[n]
  results[n]['executable_sha256']=verified[n]
bc=json.loads((raw/'bc-static.json').read_text())
for n in names:
 if n in ['arm-b','arm-c']:
  results[n]['code_words']=bc[n]['instructions']
  results[n]['dynamic']=None
 else:
  d=json.loads((raw/f'{"baseline" if n=="arm-d-proved" else n}-dynamic.json').read_text())
  results[n]['code_words']=sum(f['code_words']for f in d['functions'])
  results[n]['dynamic']=d
results['_metadata']={'input_sha256':hashlib.sha256((raw.parents[2]/'bench/raw/dev-accepted.cat').read_bytes()).hexdigest(),
 'rounds_per_session':9,'samples_per_round':50,'warmups':5,'sessions':2}
(raw/'shape-results.json').write_text(json.dumps(results,indent=2)+'\n')
def label(n):return n.removeprefix('shape-')
lines=['| Row | Session 1 ms [min–max] | /b | Session 2 ms [min–max] | /b | Code words | Dev/goldens |',
 '|---|---:|---:|---:|---:|---:|---:|']
for n in names:
 d=results[n];ts=[]
 for i in ['1','2']:
  t=d[i];ts += [f"{t['median_ms']:.3f} [{t['min_ms']:.3f}–{t['max_ms']:.3f}]",f"{t['ratio_b']:.3f}×"]
 lines.append('| '+ ' | '.join([label(n),*ts,str(d['code_words']),'310/32 ✓'])+' |')
(raw/'shape-timing-table.md').write_text('\n'.join(lines)+'\n')
lines=['| Row | Total M | emit M | ident_end M | punct M | scan_line M | lex_spans M |',
 '|---|---:|---:|---:|---:|---:|---:|']
for n in names:
 d=results[n]['dynamic']
 vals=['unavailable']+['—']*5 if d is None else [f"{d['instructions']/1e6:.3f}"]+[f"{next(f['instructions']for f in d['functions']if f['function']==fn)/1e6:.3f}"for fn in ['emit','ident_end','punct','scan_line','lex_spans']]
 lines.append('| '+' | '.join([label(n),*vals])+' |')
(raw/'shape-dynamic-table.md').write_text('\n'.join(lines)+'\n')
for n in ['postopt-s1','shape-all-combined','shape-all-postopt']:
 d=results[n];print(n,d['code_words'],d['1']['median_ms'],d['2']['median_ms'],d['image_sha256'])
print('432 timing rows verified, 24 rows summarized')
