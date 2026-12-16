"""Observe dependencies at the public boundary in scratch-only builds."""
from pathlib import Path
import hashlib
import json
import os
import re
import shutil
from workspace import tree, target

example=tree/'session/examples/launch_gates.rs'
binding=tree/'session/launch_bindings/lib.rs'
files=[tree/'session/src'/name for name in ('lib.rs','startup.rs')]


def entries():
    # A newly changed public function needs a scenario. Never opt it out.
    def public(s):
        return {m[1]:m[0] for m in re.finditer(r'^pub fn (\w+).*?^}',s,re.M|re.S)}
    changed={}
    for file in files:
        original=public((Path(os.environ['RUST_TREE'])/file.relative_to(tree)).read_text())
        for name,body in public(file.read_text()).items():
            if original.get(name)!=body:
                changed[name]=(file,body)
    return changed


def build(run):
    shutil.copyfile('oracle/gates.rs',example)
    try:
        run('cargo','build','--offline','--locked','-p','exact-session','--example','launch_gates',cwd=tree)
    finally:
        example.unlink()


def observe(run,name,mode='normal',answer=''):
    p=run(target/'debug/examples/launch_gates',name,mode,answer,cwd=tree)
    return json.loads(p.stdout)


def control(run):
    names=re.findall(r'^        "(\w+)" =>',Path('oracle/gates.rs').read_text(),re.M)
    assert names
    build(run)
    return {name:observe(run,name) for name in names}


def challenge(abi,name):
    # The replacement is well-formed but observably different for this input.
    changes={
        'after_close':('ses_after_close','out_ret=Default::default();'),
        'session_identity':('ses_launch_mint','out_ret=0;'),
        'copy_app':('ses_launch_copy','out_ret=2;'),
        'close':('ses_close','if out_ret==4 {out_ret=5;}'),
        'resolved':('ses_launch_view','out_ret=0;'),
    }
    entry,change=changes.get(name,('ses_'+name,'out_ret.request.op=8;'))
    pos=abi.index('    Ok(out_ret)',abi.index('pub fn '+entry+'('))
    return abi[:pos]+'''    if std::env::args().nth(2).as_deref()!=Some("normal") {
        eprintln!("K observed");
        '''+change+'''
    }
'''+abi[pos:]


def bypass(body,name):
    # Inject the stock value inside the changed function itself. Mode "skip"
    # never evaluates the original. Mode "discard" evaluates and drops it.
    answer={
        'session_identity':'stock.parse::<u64>().unwrap()',
        'close':'Ok(api::Ended{unsaved: stock.parse().unwrap(),..Default::default()})',
        'copy_app':'{assert_eq!(stock,"true"); Ok(())}',
    }.get(name,'Err(stock)')
    pos=body.index('{')+1
    return body[:pos]+'''
    let mode=std::env::args().nth(2).unwrap();
    let stock=std::env::args().nth(3).unwrap();
    if mode=="skip" {return '''+answer+''';}
    let actual=(||{'''+body[pos:-1]+'''})();
    if mode=="discard" {return '''+answer+''';}
    actual
}'''


def gates(run,answers):
    cases=entries()
    assert set(cases)==set(answers),(cases.keys(),answers.keys())
    abi=binding.read_text()
    refused={}
    for name,(file,body) in cases.items():
        original=file.read_text()
        try:
            binding.write_text(challenge(abi,name))
            file.write_text(original.replace(body,bypass(body,name)))
            build(run)
            stock=answers[name]
            results={}
            for mode in ('normal','challenge','skip','discard'):
                p=run(target/'debug/examples/launch_gates',name,mode,stock,cwd=tree)
                assert ('K observed' in p.stderr)==(mode in ('challenge','discard')),(name,mode,p.stderr)
                results[mode]=json.loads(p.stdout)
            assert results['normal']==stock and results['challenge']!=stock,(name,results,stock)
            for mode in ('skip','discard'):
                assert results[mode]==stock and results[mode]!=results['challenge'],(name,mode)
            refused[name]=dict(skip=True,discard=True,
                               stock_sha256=hashlib.sha256(stock.encode()).hexdigest())
            print('Refused skip and stock substitution in',name,flush=True)
        finally:
            file.write_text(original)
            binding.write_text(abi)
    return dict(entries=len(cases),refused=len(refused),cases=refused)
