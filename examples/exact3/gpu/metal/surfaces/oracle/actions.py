"""Typed selector, completion and diagnostic comparisons against the pinned Rust."""
import os, json, shutil, subprocess, re, sys
from pathlib import Path
from slots import providers, completed

module='gm_surface_actions.lsrk'
sources=providers+[module,'oracle/actions.lsrk']
def main(mode):
    work=Path(os.environ['TMPDIR'])/'actions'
    work.mkdir(exist_ok=True)
    for f in sources:
        shutil.copyfile(f,work/Path(f).name)
    commands=[]
    def run(*args):
        cmd=' '.join(args).replace(os.environ['LASER'],'$LASER')
        result=subprocess.run(args,cwd=work,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        commands.append(dict(command='cd $TMPDIR/actions && '+cmd,exit=result.returncode))
        if result.returncode:
            print(result.stdout[-4000:])
            sys.exit(result.returncode)
        return result.stdout
    laser=os.environ['LASER']
    if mode!='actions-build':
        data=json.loads(run(laser,'test','actions.lsrk','--json'))
        completed(data,'actions.lsrk')
        print('actions',data['passed'],flush=True)
        if mode=='actions-replay': return
    output=run(laser,'build',module,'--release','--lean','--emit-abi','abi','--static-lib','libactions.a')
    if mode=='actions-build': return
    a,t=map(int,re.search(r'LEAN (\d+)/(\d+)',output).groups())
    root=Path(os.environ['RUST_TREE'])/'gpu/metal/src'
    surf=(root/'surface.rs').read_text()
    def excerpt(text,first,last):
        at=text.index(first)
        return text[at:text.index(last,at)]
    rust=excerpt(surf,'format!(\n                        "the layer',';\n                }')
    message=rust[:-1].replace('self.config.width, self.config.height','fw, fh')
    header='fn mismatch(width:usize,height:usize,fw:u32,fh:u32)->String{'+message+'}\n'
    comparison=excerpt(surf,'if before == size',' {').removeprefix('if ')
    header+='fn same(before:[f64;2],size:[f64;2])->bool{'+comparison+'}\n'
    extra=Path('oracle/host_probe.rs')
    if extra.exists():
        host=(root/'host.rs').read_text()
        types=(root.parent.parent/'device/src/types.rs').read_text()
        fields=excerpt(types,'record!(AdapterIdentity {','});').split('{')[1]
        header+='# [derive(Debug,Copy,Clone)] struct AdapterIdentity{'+fields+'}\n'
        error=excerpt(host,'format!(\n                "host layer belongs',');\n        }')
        header+='fn wrong(host:AdapterIdentity,executor:AdapterIdentity)->String{'+error.replace('host.adapter, self.adapter','host, executor')+'}\n'
        header+=extra.read_text()
    else:
        header+='fn host_check(_: [u64;6]) {}\n'
    (work/'original.rs').write_text(header)
    shutil.copyfile('oracle/actions.rs',work/'actions.rs')
    run('rustc','--edition=2024','-O','actions.rs','-L','.','-lstatic=actions','-o','actions')
    count='4096' if mode=='actions-quick' else '1000000'
    result=json.loads(run('./actions',count))
    print('differential',result,flush=True)
    if mode!='check': return
    p=Path('evidence.json')
    report=json.loads(p.read_text())
    report['commands'].extend(commands)
    report['rung1']['actions_graph']=dict(approved=a,residual=t-a)
    report['rung2']['passed']+=data['passed']
    report['rung2']['action_tests']=data['passed']
    report['rung2']['generated']['actions']=result
    p.write_text(json.dumps(report,indent=2)+'\n')
if __name__=='__main__': main(sys.argv[1])
