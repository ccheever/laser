import json, os, re, shutil, subprocess, platform
from pathlib import Path

def compile_driver(tree,work,run):
    # Cargo reports the rlib it selected. No assumed deps path or guessed artifact.
    cmd=['cargo','test','--offline','--locked','-p','exact-loop','--lib','--no-run','--message-format=json']
    messages=run(cmd,tree)
    libs=[Path(p) for row in messages.splitlines() if row.startswith('{')
          for p in json.loads(row).get('filenames',[]) if p.endswith('.rlib')]
    regex,=[p for p in libs if p.name.startswith('libregex-')]
    src=tree/'loop/src'
    logs=(src/'hourly/logs.rs').read_text()
    main=(src/'hourly.rs').read_text()
    proc=(src/'process.rs').read_text()
    def body(file,key):
        i=file.index(key)
        return file[i:file.index('\n}',i)+2]
    start=main.index('const WORKSPACE:')
    rust=[main[start:main.index('];',start)+2],body(logs,'fn filename('),body(logs,'fn failed('),
          body(proc,'fn tail('),logs[logs.index('const LOG_LIMIT:'):].replace('pub(super) fn failure_log','fn failure_log')]
    (work/'reference.rs').write_text('\n'.join(rust))
    shutil.copyfile('oracle/bench.rs',work/'bench.rs')
    flags=[f'-Ldependency={p}' for p in sorted({p.parent for p in libs})]
    run(['rustc','--edition=2021','-O','bench.rs','--extern',f'regex={regex}',*flags,
         '-L.','-lstatic=storage','-o','bench'],work)

def bench(work):
    arm={}
    mac=platform.system()=='Darwin'
    samples=[]
    for i in range(7):
        pair={}
        for name in (['k','rust'] if i%2 else ['rust','k']):
            cmd=['/usr/bin/time',*(['-l'] if mac else ['-f','%M']),'./bench',name]
            result=subprocess.run(cmd,cwd=work,text=True,capture_output=True,check=True)
            rss=int(re.search(r'(\d+) +maximum resident set size',result.stderr)[1])//1024 if mac else int(result.stderr)
            pair[name]={'ns':int(result.stdout),'peak_rss_kib':rss}
        print(json.dumps(pair),flush=True)
        samples.append(pair)
    return samples
