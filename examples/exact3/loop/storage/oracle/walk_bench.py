"""The original test supplies its own timer around open and prune."""
import json, platform, re, shutil, subprocess
import integrate

case='hourly::storage::tests::pruning_lists_only_the_root_and_the_removed_directories'

def build(work, tree, cargo, run, overlay):
    binaries={}
    for name in ['rust','k']:
        # Use distinct codegen unit counts to keep Cargo's two profiles apart.
        profile=['--config','profile.test.package.exact-loop.opt-level=3',
                 '--config','profile.test.package.exact-loop.codegen-units='+('14' if name=='rust' else '13')]
        cwd=tree
        if name=='k':
            cwd,_=integrate.install(work,'storage',lambda _:overlay('bench-adapter'),tree)
        output=run(cargo+profile+['--lib','--no-run','--message-format=json'],cwd)
        binary,=[j['executable'] for j in map(json.loads,output.splitlines())
                 if j.get('executable') and j['target']['name']=='exact_loop']
        names=run([binary,'--list'],cwd)
        assert case in names and ('hourly::storage_ffi::storage_contract' in names)==(name=='k')
        binaries[name]=binary
    return binaries

def timed(binary):
    mac=platform.system()=='Darwin'
    cmd=['/usr/bin/time',*(['-l'] if mac else ['-f','%M']),binary,'--exact',case,'--nocapture']
    p=subprocess.run(cmd,text=True,capture_output=True,check=True)
    assert '1 passed' in p.stdout
    values=re.findall(r'^(8|64) entries: .*?, (\d+) us$',p.stdout,re.M)
    assert [w for w,t in values]==['8','64'],p.stdout
    rss=int(re.search(r'(\d+) +maximum resident set size',p.stderr)[1])//1024 if mac else int(p.stderr.splitlines()[-1])
    return dict(us={w:int(t) for w,t in values},peak_rss_kib=rss)

def measure(binaries):
    data=[]
    for i in range(9):
        order=['rust','rust'] if i>=7 else (['k','rust'] if i%2 else ['rust','k'])
        pair=[dict(engine=name,**timed(binaries[name])) for name in order]
        print(pair,flush=True)
        data.append(pair)
    return data
