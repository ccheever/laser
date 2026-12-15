import json,os,shutil,subprocess,resource,sys,platform
from pathlib import Path
from join import root

def link(work):
    lib=work/'libweb_edits.rlib'
    subprocess.run(['rustc','--edition=2021','--crate-name','web_edits','--crate-type=rlib','-O','abi/web.rs','-L',work,'-l','static=web','-o',lib],cwd=work,check=True)
    return lib

def native(work,tree,lib,bench=False):
    docs=subprocess.check_output(['cargo','build','--offline','--locked','--release','-p','contract-syntax','-p','exact-diag','--message-format=json'],cwd=tree,text=True)
    flags=['rustc','--edition=2021','-O','--extern','web_edits='+str(lib)]
    deps={}
    for row in map(json.loads,docs.splitlines()):
        if row['reason']!='compiler-artifact': continue
        for f in row['filenames']:
            flags.extend(['-L','dependency='+str(Path(f).parent)])
            name=row['target']['name']
            if name in ('contract_syntax','serde','serde_json') and f.endswith('.rlib'):
                deps[name]=f
    for key,f in deps.items(): flags.extend(['--extern',key+'='+f])
    shutil.copyfile(tree/'web/src/paint_ranges.rs',work/'paint_ranges.rs')
    # Serde serializes only the benchmark's reference comparison.
    adapter=(root/'oracle/adapter/paint_ranges.rs').read_text()
    (work/'candidate.rs').write_text('#[derive(serde::Serialize)]\n'+adapter)
    name='bench' if bench else 'sweep'
    shutil.copyfile(root/f'oracle/{name}.rs',work/f'{name}.rs')
    subprocess.run([*flags,'-Cpanic=abort',name+'.rs','-o',name],cwd=work,check=True)
    p=subprocess.Popen(['./'+name],cwd=work,stdout=subprocess.PIPE,text=True)
    pid,status,usage=os.wait4(p.pid,0)
    p.returncode=os.waitstatus_to_exitcode(status)
    output=p.stdout.read()
    print(output,flush=True)
    assert p.returncode==0
    return dict(output=output,peak_rss_bytes=usage.ru_maxrss*(1 if platform.system()=='Darwin' else 1024))
