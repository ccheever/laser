#!/usr/bin/env python3
"""Derive tables without running Lean.
Usage: python3 showcase/checking/analyze.py [--raw raw/cc0]
Writes derived.json and tables.md under the raw directory. A declaration's
sampled peak is max observed lean/leanchecker RSS between begin/end markers;
sub-0.5s declarations may have no sample. Module mtime gaps include intervening
code generation/linking and are estimates, not isolated elaboration times.
"""
import argparse, bisect, json, re
from pathlib import Path


def build_rows(base, meta):
    file=Path(str(base)+'.oleans.json')
    if not file.exists(): return []
    samples=[json.loads(s) for s in Path(str(base)+'.samples.jsonl').read_text().splitlines()]
    lines=Path(str(base)+'.log').read_text(errors='replace')
    lake={}
    for name,num,unit in re.findall(r'Built (\S+) \(([\d.]+)(ms|s)\)',lines):
        lake[name]=float(num)/1000 if unit=='ms' else float(num)
    processes={}
    for sample in samples:
        for proc in sample['processes']:
            if not proc['exe'].endswith('/bin/lean'): continue
            r=processes.setdefault(proc['pid'],{'first':sample['epoch'],'last':sample['epoch'],'peak':0})
            r['last']=sample['epoch']; r['peak']=max(r['peak'],proc['rss'])
    prev=meta['epoch']; rows=[]
    for o in json.loads(file.read_text()):
        if o['mtime']<meta['epoch']: continue
        name=o['path'].split('/lib/lean/')[1][:-6].replace('/','.')
        rss=max((p['rss'] for s in samples if prev<=s['epoch']<=o['mtime']
                 for p in s['processes'] if p['exe'].endswith('/bin/lean')),default=0)
        # A module can finish between samples; matching only its olean write
        # can accidentally select the next process. In a serial build the
        # longest overlap with the preceding olean interval identifies it.
        def overlap(r):
            return max(0,min(r['last'],o['mtime'])-max(r['first'],prev))
        overlapping=[r for r in processes.values() if overlap(r)>0]
        if overlapping:
            process_peak=max(overlapping,key=overlap)['peak']
        else:
            candidates=[r for r in processes.values() if r['first']-.5 <= o['mtime'] <= r['last']+.5]
            nearest=min(candidates,key=lambda r:max(r['first']-o['mtime'],o['mtime']-r['last'],0),default=None)
            process_peak=nearest['peak'] if nearest else None
        rows.append({'process_peak_bytes':process_peak,'module':name,'mtime_gap_s':o['mtime']-prev,'lake_s':lake.get(name),
                     'interval_peak_bytes':rss,'olean_bytes':o['size'],'tag':meta['tag']})
        prev=o['mtime']
    return rows


def profile_rows(path, raw):
    tag=path.name.removesuffix('.tsv')
    sample_path=raw/(tag+'.samples.jsonl')
    samples=[]
    if sample_path.exists():
        for line in sample_path.read_text().splitlines():
            s=json.loads(line)
            if 'mono_ns' not in s: continue
            rss=max((p['rss'] for p in s['processes']
                     if p['exe'].endswith(('/bin/lean','/bin/leanchecker'))),default=0)
            samples.append((s['mono_ns'],rss))
    event_peaks={}
    if sample_path.exists():
        for line in sample_path.read_text().splitlines():
            s=json.loads(line); e=(s.get('event') or '').split('\t')
            if len(e)>=4 and e[0]=='begin':
                rss=max((p['rss'] for p in s['processes'] if p['exe'].endswith('/bin/lean')),default=0)
                event_peaks[e[3]]=max(event_peaks.get(e[3],0),rss)
    times=[s[0] for s in samples]
    begins={}; decls=[]; marks={}
    for line in path.read_text().splitlines():
        cols=line.split('\t')
        if len(cols)<2: continue
        if cols[0]=='begin': begins[cols[3]]=int(cols[1])
        elif cols[0]=='end':
            finish=int(cols[1]); begin=begins.pop(cols[3],finish)
            lo=bisect.bisect_left(times,begin); hi=bisect.bisect_right(times,finish)
            decls.append({'module':cols[2],'name':cols[3],'kind':cols[4],
                          'seconds':int(cols[5])/1e9,'begin_ns':begin,'end_ns':finish,
                          'sampled_peak_bytes':event_peaks.get(cols[3])})
        else: marks[cols[0]]=int(cols[1])
    bymodule={}
    for d in decls:
        bymodule[d['module']]=bymodule.get(d['module'],0)+d['seconds']
    return {'marks':marks,'count':len(decls),'kernel_seconds':sum(d['seconds'] for d in decls),
            'modules':bymodule,'top30':sorted(decls,key=lambda d:d['seconds'],reverse=True)[:30],
            'unfinished':begins,'declarations':decls}


def main():
    a=argparse.ArgumentParser(description=__doc__); a.add_argument('--raw',default='raw/cc0')
    raw=Path(a.parse_args().raw); result={'builds':{},'profiles':{}}; md=[]
    for p in sorted(raw.glob('build-*.json')):
        if p.name.endswith(('.oleans.json','.inner.json')): continue
        meta=json.loads(p.read_text()); base=p.with_suffix('')
        if 'tag' not in meta: continue
        rows=build_rows(base,meta)
        result['builds'][p.stem]={'metadata':meta,'modules':rows}
        md.extend([f'## {p.stem}', '', '| Module | Mtime gap s | Lake s | Process RSS GB | Interval RSS GB |',
                   '|---|---:|---:|---:|---:|'])
        for r in sorted(rows,key=lambda r:r['mtime_gap_s'],reverse=True)[:20]:
            process_rss=f"{r['process_peak_bytes']/1e9:.3f}" if r['process_peak_bytes'] else '—'
            md.append(f"| {r['module']} | {r['mtime_gap_s']:.3f} | {r['lake_s']} | {process_rss} | {r['interval_peak_bytes']/1e9:.3f} |")
    for inv in sorted(raw.glob('*.tsv.modules.tsv')):
        modules=[]
        for line in inv.read_text().splitlines():
            cols=line.split('\t')
            if len(cols)==2 and '/.elan/toolchains/' in cols[1]: modules.append(cols[0])
        if modules:
            name=inv.name.removesuffix('.tsv.modules.tsv')+'-toolchain.txt'
            (raw/name).write_text('\n'.join(modules)+'\n')
    for p in sorted(raw.glob('*.tsv')):
        if p.name.endswith(('.modules.tsv','.deps.tsv')): continue
        prof=profile_rows(p,raw); result['profiles'][p.stem]=prof
        md.extend([f'## {p.stem}', '', f"Kernel sum {prof['kernel_seconds']:.6f} s; {prof['count']} declarations.",
                   '', '| Module | Declaration | Kind | Kernel s | Sampled peak GB |', '|---|---|---|---:|---:|'])
        for d in prof['top30']:
            rss=d['sampled_peak_bytes']; v=f'{rss/1e9:.3f}' if rss else '—'
            md.append(f"| {d['module']} | {d['name']} | {d['kind']} | {d['seconds']:.6f} | {v} |")
    closure_file=raw/'source-closures.json'
    if closure_file.exists():
        result['target_builds']={}
        for target,scan in json.loads(closure_file.read_text()).items():
            rows={}
            for build in result['builds'].values():
                if not build['metadata'].get('cold'): continue
                for row in build['modules']:
                    if row['module'] in scan['local_modules']: rows[row['module']]=row
            ordered=sorted(rows.values(),key=lambda r:-r['mtime_gap_s'])
            result['target_builds'][target]={'available':len(rows),'source_closure_count':len(scan['local_modules']),
                                           'top20':ordered[:20]}
            md.extend([f'## Target build closure: {target}', '',
                       f'{len(rows)} timed modules of {len(scan["local_modules"])} source-import modules.', '',
                       '| Module | Mtime gap s | Lake s | Process RSS GB |', '|---|---:|---:|---:|'])
            for row in ordered[:20]:
                rss=row['process_peak_bytes']; rss=f'{rss/1e9:.3f}' if rss else '—'
                md.append(f"| {row['module']} | {row['mtime_gap_s']:.3f} | {row['lake_s']} | {rss} |")
    (raw/'derived.json').write_text(json.dumps(result,indent=2))
    (raw/'tables.md').write_text('\n'.join(md)+'\n')
    ledger=['| Tag | UTC start | Command s / status | Peak GB | Start uptime |','|---|---|---:|---:|---|']
    for file in sorted(raw.glob('*.json')):
        entry=json.loads(file.read_text())
        if not isinstance(entry,dict) or not all(k in entry for k in ['tag','utc','command','uptime']): continue
        peak=max(entry.get('sampled_peak_bytes',0),entry.get('wait4_maxrss_bytes',0))/1e9
        if 'command_seconds' in entry: value=f"{entry['command_seconds']:.3f}"
        elif 'minimum_command_seconds' in entry: value=f">{entry['minimum_command_seconds']:.3f}"
        else: value='censored/running'
        status='censored' if entry.get('censored') else entry.get('command_rc',entry.get('wrapper_rc','running'))
        ledger.append(f"| `{entry['tag']}` | {entry['utc']} | {value} / {status} | {peak:.3f} | {entry['uptime']} |")
    (raw/'ledger.md').write_text('\n'.join(ledger)+'\n')
    print(f"{len(result['builds'])} builds, {len(result['profiles'])} profiles -> {raw}/derived.json, tables.md")

if __name__=='__main__': main()
