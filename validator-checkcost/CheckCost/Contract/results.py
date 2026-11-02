#!/usr/bin/env python3
"""[observed] Summarize guarded replays; keep paired measurements and projections distinct."""
import csv
import hashlib
import json
from pathlib import Path
import statistics

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[2]
RAW=ROOT/'raw/ck1z'


def intervals(path):
    rows=[]
    for line in path.read_text().splitlines():
        f=line.split('\t')
        if f[0]=='end': rows.append({'name':f[3],'module':f[2],'kind':f[4],'seconds':int(f[5])/1e9})
    return rows


def run(tag):
    meta=json.loads((RAW/(tag+'.json')).read_text())
    assert meta['command_rc']==0,tag
    events=RAW/(tag+'.tsv')
    rows=intervals(events)
    assert any(l.startswith('replay_end\t') for l in events.read_text().splitlines()),tag
    return {'tag':tag,'utc':meta['utc'],'kernel_seconds':sum(r['seconds'] for r in rows),
            'command_seconds':meta['command_seconds'],
            'peak_bytes':max(meta['sampled_peak_bytes'],meta['wait4_maxrss_bytes']),
            'uptime':meta['uptime'],'uptime_end':meta['uptime_end'],
            'declarations':rows}


def baseline(path):
    rows=intervals(path)
    return sum(r['seconds'] for r in rows if r['module']=='ZContract')


if __name__=='__main__':
    runs=[run(f'{v}-{i}') for i in range(1,4) for v in ['original','replacement']]
    groups={v:[r for r in runs if r['tag'].startswith(v+'-')] for v in ['original','replacement']}
    for v, rs in groups.items():
        names={r['name'] for r in rs[0]['declarations']}
        assert all({r['name'] for r in x['declarations']}==names for x in rs),v
        if v=='original': assert len(names)==2
        else: assert all(r['module'].startswith('CheckCost.Contract') for r in rs[0]['declarations'])
    medians={v:statistics.median(r['kernel_seconds'] for r in rs) for v,rs in groups.items()}
    nr=groups['replacement']
    per_run=[{x['name']:x['seconds'] for x in run['declarations']} for run in nr]
    costs={name:statistics.median(sample[name] for sample in per_run) for name in per_run[0]}
    max_observed=max((row['seconds'],row['name'],r['tag']) for r in nr for row in r['declarations'])
    assert max_observed[0]<3, max_observed
    assert max(r['peak_bytes'] for r in nr)<8e9
    lz4=ROOT/'raw/cc0/lz4-project.tsv'
    s3=ROOT.parent/'sc-cc0-build/raw/cc0b/s3-project.tsv'
    projection={}
    for label,path,wall,peak in [('lz4',lz4,413.606,64.620),('s3',s3,2951.712674,65.830)]:
        removed=baseline(path)
        projection[label]={'baseline_wall_seconds':wall,'baseline_peak_gb':peak,
                           'removed_kernel_seconds':removed,'added_kernel_seconds':medians['replacement'],
                           'projected_wall_seconds':wall-removed+medians['replacement'],
                           'saving_seconds':removed-medians['replacement'],
                           'input':str(path),'input_sha256':hashlib.sha256(path.read_bytes()).hexdigest()}
    sizes=[]
    if (RAW/'sizes.tsv').exists():
        with (RAW/'sizes.tsv').open() as f: sizes=list(csv.DictReader(f,delimiter='\t'))
    result={'runs':runs,'kernel_medians':medians,'factor':medians['original']/medians['replacement'],
            'peak_medians':{v:statistics.median(r['peak_bytes'] for r in rs) for v,rs in groups.items()},
            'peak_maxima':{v:max(r['peak_bytes'] for r in rs) for v,rs in groups.items()},
            'replacement_additions':len(nr[0]['declarations']),
            'replacement_kind_counts':{k:sum(r['kind']==k for r in nr[0]['declarations']) for k in {r['kind'] for r in nr[0]['declarations']}},
            'maximum_observed':{'seconds':max_observed[0],'name':max_observed[1],'tag':max_observed[2]},
            'declaration_medians':costs,'projection':projection,'sizes':sizes}
    for tag in ['s3-substitution','lz4-substitution']:
        if (RAW/(tag+'.inner.json')).exists() and json.loads((RAW/(tag+'.json')).read_text()).get('command_rc')==0:
            result[tag]=run(tag)
    (RAW/'results.json').write_text(json.dumps(result,indent=2)+'\n')
    print(json.dumps({k:result[k] for k in ['kernel_medians','factor','peak_medians','replacement_additions','maximum_observed','projection']},indent=2))
