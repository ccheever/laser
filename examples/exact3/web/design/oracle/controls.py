"""Compile and execute a result substitution for every distinct adapter entry."""
import json, os, re, shutil, subprocess
from witness import owners
from stage import root,work
from harvest import tree


def challenged(names):
    """Perturb the successful return at the native boundary, before Rust consumes it."""
    found=set()
    args=[]
    for owner,path in [(None,'abi/design.rs'),*owners.items()]:
        lib='design_'+owner if owner else 'design'
        def wrap(m):
            name=(owner+'.' if owner else '')+m['name']
            if name not in names: return m[0]
            assert name not in found
            found.add(name)
            return (m['signature']+'\n        (|| -> '+m['result']+' {'+m['body']+
                    '\n        })().map(|v| if std::env::var_os("DESIGN_CHALLENGE").is_some() { !v } else { v })\n'+m['indent']+'}')
        src=re.sub(r'(?P<signature>^(?P<indent> *)pub fn (?:r#)?(?P<name>\w+)\([^\n]*\) -> (?P<result>Result<[^>\n]+>) \{)(?P<body>.*?)^(?P=indent)\}',
                   wrap,(work/path).read_text(),flags=re.M|re.S)
        (work/'challenged.rs').write_text(src)
        rlib='libchallenge_'+lib+'.rlib'
        subprocess.run(['rustc','--edition=2021','--crate-type=rlib','--crate-name',lib,
                        'challenged.rs','-L','.','-l','static='+lib,'-o',rlib],cwd=work,check=True)
        args+=['--extern',lib+'='+rlib]
    assert found==names,names-found
    return args

def controls():
    inventory=json.loads((root/'oracle/entries.json').read_text())
    names={site.split(':')[-1] for variant in inventory.values() for f in variant.values() for site in f['sites']}
    for p in ['controls.rs','shape.tsv']:
        shutil.copyfile(root/'oracle'/p,work/p)
    output=(tree/'web/src/output.rs').read_text()
    (work/'stock_output.rs').write_text(output[output.index('pub(crate) fn append_scheme'):output.index('pub(crate) fn open_document')])
    cmd=['rustc','--edition=2021','controls.rs','-o','substitute']
    cmd+=challenged(names)
    refused=[]
    for name in ['',*sorted(names)]:
        subprocess.run(cmd,cwd=work,env=dict(os.environ,DESIGN_SUBSTITUTE=name),check=True)
        ordinary=dict(os.environ)
        ordinary.pop('DESIGN_CHALLENGE',None)
        r=subprocess.run(['./substitute'],cwd=work,capture_output=True,text=True,env=ordinary)
        assert set(r.stdout.splitlines())==names,(r.stderr,names-set(r.stdout.splitlines()))
        assert r.returncode==0,r.stderr
        r=subprocess.run(['./substitute'],cwd=work,capture_output=True,text=True,env=dict(ordinary,DESIGN_CHALLENGE='1'))
        if name:
            assert r.returncode and 'discarded K result at '+name in r.stderr,(name,r)
            refused.append(name)
        else:
            assert r.returncode==0,r.stderr
        print(name or 'baseline',r.returncode,flush=True)
    return dict(entries=len(names),refused=len(refused),substitutions=refused)

if __name__=='__main__': controls()
