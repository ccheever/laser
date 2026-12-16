"""Control for adapters which enter K but discard its result.

Only the disposable split build gets this module. Choose an early refusal
so that two evaluations cannot publish, spawn Git or invoke a real gate.
The schema sentinel is written after the native call, before conversion.
"""
from pathlib import Path
import os, re, subprocess

def entries(original):
    head=original[:original.index('fn run(')]
    names=re.findall(r'^(?:pub )?fn (\w+)\([^)]*',head,re.M)
    assert names and all(n in ['check','check_admission','submit','submit_with'] for n in names)
    return names

def install(lib,original):
    src=lib/'src'
    names=entries(original)
    probe=(src/'queue_bindings.rs').read_text()
    pos=probe.index('    Ok(out_ret)',probe.index('pub fn lo_queue_step('))
    (src/'queue_bindings.rs').write_text(probe[:pos]+'''
    #[cfg(test)]
    if out_ret == 0 && std::env::var_os("QUEUE_STAMP").is_some() {
        assert_eq!(state[12],112);
        bytes[0]=97;
    }
'''+probe[pos:])
    stock=original[original.index('fn run('):original.index('#[cfg(test)]\nmod tests;')]
    stock=stock.replace('fn run(', 'pub(super) fn run(',1)
    stock=stock.replace('fn check_union(', 'pub(super) fn check_union(',1)
    path=src/'queue.rs'
    adapter=path.read_text()
    end=adapter.index('\n    v\n}',adapter.index('fn run('))
    path.write_text(adapter[:end]+'''
    #[cfg(test)]
    if std::env::var_os("QUEUE_REPLACE").is_some() {
        return reference::run(options,mode,|_,_,_,_,_|unreachable!());
    }
'''+adapter[end:]+'''
#[cfg(test)]
mod reference {
    use super::*;
'''+stock+'''
}
#[cfg(test)]
pub(crate) fn answer_control(name: &str) {
    let options=SubmitOptions {
        root: PathBuf::from("missing-control-directory"), branch: "lane/control".into(),
        message: "".into(), owner: "".into(), owner_override: None,
        cache: PathBuf::new(), deny: None,
    };
    let mode=match name {
        "check"|"check_admission"=> Mode::Check { use_tip_message:false, admission:name=="check_admission" },
        _=>Mode::Submit,
    };
    let mut expected=reference::run(&options,mode,|_,_,_,_,_|unreachable!());
    let mut got=match name {
        "check"=>check(&options,false),
        "check_admission"=>check_admission(&options,false),
        "submit"=>submit(&options),
        "submit_with"=>submit_with(&options,|_,_|unreachable!()),
        _=>unreachable!(),
    };
    expected.wall_ms=0;
    got.wall_ms=0;
    if std::env::var_os("QUEUE_STAMP").is_some(){
        assert_eq!(got.schema,97,"K publication discarded");
        got.schema=1;
    }
    assert_eq!(serde_json::to_value(&got).unwrap(),serde_json::to_value(&expected).unwrap());
}
''')
    with path.open('a') as f:
        f.write((Path(__file__).parent/'concurrent.rs').read_text())
    with (src/'lib.rs').open('a') as f:
        f.write('\n#[cfg(test)] mod queue_return_controls {\n')
        f.write('#[test] fn concurrent_union(){crate::queue::concurrent_control();}\n')
        for n in names:
            f.write('#[test] fn '+n+'(){crate::queue::answer_control("'+n+'");}\n')
        f.write('}\n')

def audit(work,tree):
    names=entries((tree/'loop/src/queue.rs').read_text())
    binary=work/'adapter'/re.search(r'Running .* \((.*)\)',(work/'adapter-lib.log').read_text())[1]
    refused=[]
    for n in names:
        for stamp,replace in [(False,False),(True,False),(True,True)]:
            env=dict(os.environ)
            if stamp: env['QUEUE_STAMP']='1'
            if replace: env['QUEUE_REPLACE']='1'
            cmd=[binary,'--exact','queue_return_controls::'+n]
            p=subprocess.run(cmd,cwd=work/'adapter/loop',env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            assert 'running 1 test' in p.stdout,p.stdout
            if replace:
                assert p.returncode!=0 and 'K publication discarded' in p.stdout,p.stdout
                refused.append(n)
            else: assert p.returncode==0,p.stdout
    return dict(entries=names,refused=refused,checks_per_entry=3)
