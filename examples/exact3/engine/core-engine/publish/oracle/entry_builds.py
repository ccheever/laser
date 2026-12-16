"""Build individual call-then-discard faults against the generated Rust API.

Stock Rust has no queue/view ABI. For this layer use a typed Rust closure
as the supplier of the stock result. The enclosing engine comparisons and
the executable skip controls in sites.py run independently.
"""
from pathlib import Path as P
import json, re, subprocess
from adapter.install import bindings, package
from run import work, abi, run, laser

def body(src,op):
    pos=src.index(f'crate::skip("{op}")')
    lo=src.rindex('pub fn ',0,pos)
    indent=src[src.rindex('\n',0,lo)+1:lo]
    end=src.index('\n'+indent+'}',pos)
    return src[lo:end]

def verify_instrumentation(src,folder):
    # Validate the generator as well as the staged file. Undo only the
    # known test hooks. Even a shared edit in install.bindings must leave
    # every production return identical to laserc's uninstrumented API.
    before,view=src.split('\npub mod view {\n')
    before=before.removesuffix(P('oracle/adapter/observe.rs').read_text())
    view=view.removesuffix('\n}\n')
    for name,text in [('publish',before),('view',view)]:
        raw=re.sub(r'\n        if crate::skip\("\w+"\) \{return Err\((?:LaserError::ContractViolation|Error::Refused)\);\}', '',text)
        raw=re.sub(r'\n (?:   |       )crate::observe\("\w+"\);','',raw)
        if raw!=(folder/(name+'.rs')).read_text():
            raise ValueError('changed uninstrumented '+name+' API')

def check_binding(src,expected,ops):
    for op in ops:
        if body(src,op).split(' {\n',1)[1]!=body(expected,op).split(' {\n',1)[1]:
            raise ValueError('changed return from '+op)
    if src.split('\npub mod sizes {')[0]!=expected:
        raise ValueError('changed publication bindings')

def trial(src,op):
    section=body(src,op)
    start=section.index(') -> Result<')
    ty=section[start+len(') -> '):section.index(' {\n')]
    # Preserve the whole path through status and the observation. Change
    # only where the final Rust Result comes from, independently by entry.
    sig=section[:start]+', stock: impl FnOnce() -> '+ty
    sig+=section[start:section.index(' {\n')+2]
    block=section[section.index(' {\n')+2:]
    changed=sig+'\n        let _: '+ty+' = (|| {'+block+'\n        })();\n        stock()'
    return src.replace(section,changed,1)

def builds():
    original=(work/'tree'/package/'publish-k/lib.rs').read_text()
    expected=bindings(abi)
    verify_instrumentation(expected,abi)
    ops=sorted(json.loads((work/'sites-result.json').read_text())['operations'])
    check_binding(original,expected,ops)
    folder=work/'entry-builds'
    folder.mkdir(exist_ok=True)
    refused=[]
    for op in ops:
        src=trial(original,op)
        path=folder/'variant.rs'
        path.write_text(src)
        subprocess.run(['rustc','--edition=2021','--crate-type=lib','--emit=metadata',
                        '-A','warnings',path,'-o',folder/'variant.rmeta'],check=True)
        try: check_binding(src,expected,ops)
        except ValueError as error:
            assert str(error)=='changed return from '+op
            refused.append(op)
        else: raise AssertionError(op)
    info=dict(compiler=run(laser,'--version').strip(),rustc=run('rustc','--version').strip(),
              builds=len(ops),refused=len(refused),operations=refused)
    (work/'entry-builds.json').write_text(json.dumps(info,indent=2)+'\n')
    print('Independent Rust binding builds rejected',len(refused),'of',len(ops))

if __name__=='__main__': builds()
