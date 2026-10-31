#!/usr/bin/env python3
"""[inferred] Unprivileged, diagnostic-only self sampling on four parity inputs.
No profiling signal/timer is enabled in the benchmark session processes.
"""
import argparse,collections,hashlib,json,os,pathlib,shutil,subprocess
repo=pathlib.Path(__file__).resolve().parents[3]
p=argparse.ArgumentParser()
p.add_argument('--bin',type=pathlib.Path,required=True)
p.add_argument('--out',type=pathlib.Path,required=True)
a=p.parse_args()
a.out.mkdir(parents=True,exist_ok=False)
bin=a.out.resolve()/'profile-harness'
shutil.copy2(a.bin,bin)
symdir=a.out/'profile-harness.dSYM'
subprocess.run(['dsymutil',str(bin),'-o',str(symdir)],check=True)
sym=symdir/'Contents/Resources/DWARF/profile-harness'
manifest=json.loads((repo/'showcase/json/bench/raw/generated/manifest.json').read_text())
inputs={e['name']:e for e in manifest['entries'] if e['set']=='parity'}
profiles=[]
for name in ['canada','citm_catalog','twitter','gsoc-2018']:
    inp=inputs[f'jsonexamples/{name}.json']
    for stage in ['grammar','convert']:
        prefix=a.out/f'profile-{name}-{stage}'
        pcpath=prefix.with_suffix('.pcs')
        env={**os.environ,'JSON_SELF_PROFILE':str(pcpath.resolve())}
        cmd=[str(bin),'--bench',inp['path'],'--arm','p-stage2','--tier','3','--stage',stage,
             '--converter','original','--iters',str(1800 if name=='canada' else 10000),'--warmup','5']
        run=subprocess.run(cmd,capture_output=True,text=True,env=env,check=True)
        prefix.with_suffix('.json').write_text(run.stdout)
        pairs=[(s.split()[0],int(s.split()[1])) for s in pcpath.read_text().splitlines() if not s.startswith('#')]
        symbols=subprocess.run(['atos','-o',str(sym),'--offset','-i','-d','@@PC@@']+[s for s,n in pairs],
                               capture_output=True,text=True,check=True).stdout.split('@@PC@@')
        if not symbols[-1].strip(): symbols.pop()
        assert len(symbols)==len(pairs)
        groups=collections.Counter();pcs=[]
        for (addr,count),symbol in zip(pairs,symbols):
            symbol=symbol.strip()
            pcs.append({'offset':addr,'samples':count,'symbol':symbol})
            groups[symbol.split(' (in ')[0]]+=count
        row={'profile':pcpath.name,'input_sha256':inp['sha256'],'command':cmd,
             'samples':sum(n for s,n in pairs),'top':groups.most_common(15),'pcs':pcs}
        profiles.append(row)
        print(pcpath.name,row['samples'],flush=True)
(a.out/'profiles-symbolized.json').write_text(json.dumps({
    'binary_sha256':hashlib.sha256(bin.read_bytes()).hexdigest(),
    'method':'in-process ITIMER_PROF, requested 1ms; sampled PCs with DWARF inline frames',
    'profiles':profiles},indent=2)+'\n')
