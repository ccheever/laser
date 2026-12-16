"""Link unmodified pin bodies and the production adapter in one small differential executable."""
from pathlib import Path
import json, os, re, subprocess

here=Path.cwd()/'oracle'
work=Path(os.environ['POLICY_BUILD'])
src=Path(os.environ['RUST_TREE'])/'loop/src'

def section(s,a,b):
    return s[s.index(a):s.index(b,s.index(a))]

def prepare():
    lib=(src/'lib.rs').read_text()
    units=(src/'units.rs').read_text()
    helpers='use std::path::{Path,Component};\n'+section(lib,'const TABLE_SCHEMA:', '#[cfg(test)]')
    helpers+='mod units { use serde::{Deserialize,Serialize};\n'
    helpers+=section(units,"type Command<'a>",'type CopySignature')
    helpers+=section(units,'#[derive(Clone, Debug, Default, Deserialize)]','impl Platform {')
    helpers+='impl Unit {\n'+section(units,'    fn command(&self)','    pub(crate) fn price')+'}\n'
    helpers+=section(units,'pub(crate) fn file_unit','/// A change to one')+'}\n'
    for name in ['owners','pieces']:
        helpers+=f'#[path="{src}/{name}.rs"] mod stock_{name};\n'
    (work/'stock.rs').write_text(helpers)
    cmd=['cargo','build','--offline','--locked','--release','-p','exact-loop','--lib','--message-format=json']
    lines=subprocess.check_output(cmd,cwd=src,text=True)
    libs={}
    deps=set()
    for obj in map(json.loads,lines.splitlines()):
        for f in obj.get('filenames',[]):
            if f.endswith(('.rlib','.so','.dylib')):
                libs[obj['target']['name']]=Path(f)
                deps.add(Path(f).parent)
    return ['rustc','--edition=2021','-Awarnings','-Cpanic=abort',str(here/'paired.rs'),
            *['--extern='+n+'='+str(libs[n]) for n in ('exact_loop','toml','exact_piece_table','serde','serde_json')],
            *['-Ldependency='+str(d) for d in sorted(deps)],
            '-L.','-lstatic=policy','-o','pair']

# Redirect just a binding argument, never the adapter argument. A healthy
# adapter must return the new K answer even when stock would return the old one.
extensions={
 'page':('lo_policy_page','head','b"leaf"','Err(crate::original().row(&"z".repeat(65537)).unwrap_err())'),
 'borrowed':('lo_policy_borrowed_error','files','&[]','crate::stock_read_error("read failed")'),
}
owners_of_probe={'page':'row','borrowed':'observe'}
controls={
 'parse':('lo_policy_parse','s','b"owner=[]"','match crate::stock_owners::Owners::parse(text) { Err(msg)=>Err(msg), Ok(_)=>k_result }'),
 'row':('lo_policy_view','path','b"leaf"','Err(crate::original().row(path).unwrap_err())'),
 'shared':('lo_policy_shared','file','b"owners.toml"','crate::original().shared_file(file)'),
 'coverage':('lo_policy_coverage','names','&[]','crate::original().coverage(["none"])'),
 'authorize':('lo_policy_resume','file','b"leaf"','crate::stock_auth(file)'),
 'validate':('pt_run','after','b"!"','crate::stock_pieces::validate(s)'),
 'public':('pt_run','after','b"!"','crate::stock_pieces::transition(before,after)'),
 'ceilings':('lo_policy_ceilings','s','b"!"','crate::stock_pieces::ceilings(s)'),
 'bounds':('lo_policy_bounds','file','b"other"','crate::stock_pieces::replay_bounds(file,s)'),
 'revision':('lo_policy_transition','after','b"!"','crate::stock_revision()'),
 'observe':('lo_policy_read','value','&[255]','crate::stock_revision()'),
}

def compile_pair(cmd, fault=None, optimized=False):
    binding=(work/'abi/policy.rs').read_text()
    if not optimized:
        for key,(fn,arg,value,_) in (controls|extensions).items():
            pos=binding.index('{',binding.index('pub fn '+fn+'('))+1
            binding=binding[:pos]+f'\nlet {arg}=if crate::shift("{key}") {{ {value} }} else {{ {arg} }};'+binding[pos:]
    (work/'paired_abi.rs').write_text(binding)
    entries=[]
    for name in ['pieces','owners']:
        s=(here/'adapter'/f'{name}.rs').read_text().replace('/abi/policy.rs','/paired_abi.rs')
        entries+=re.findall(r'entered\("([^"]+)"\)',s)
        entry=owners_of_probe.get(fault,fault)
        if fault and f'entered("{entry}")' in s:
            # Put the genuine stock answer after the call, including after any early return.
            pos=s.index(f'entered("{entry}")')
            start=s.rindex('pub',0,pos)
            indent=s[s.rindex('\n',0,start)+1:start]
            a=s.index('{',start)+1
            b=s.index('\n'+indent+'}',pos)
            s=s[:a]+'\nlet k_result=(||{'+s[a:b]+'\n})();\nif std::hint::black_box(false){return k_result;}\n'+(controls|extensions)[fault][-1]+s[b:]
        (work/f'pair_{name}.rs').write_text(s)
    assert sorted(entries)==sorted(controls),entries
    subprocess.run(cmd+(['-O'] if optimized else []),cwd=work,check=True)
    return sorted(entries)

def probe(cmd):
    entries=compile_pair(cmd)+sorted(extensions)
    for key in entries:
        subprocess.run(['./pair','probe',key],cwd=work,check=True)
    refused=[]
    for key in entries:
        compile_pair(cmd,key)
        p=subprocess.run(['./pair','probe',key],cwd=work,text=True,capture_output=True)
        assert p.returncode and 'ignored K result '+key in p.stderr,(key,p.stderr)
        refused.append(key)
    return dict(entries=len(entries),refused=len(refused),keys=refused)

def check(mode):
    cmd=prepare()
    if mode=='controls': return probe(cmd)
    compile_pair(cmd,optimized=True)
    review=subprocess.check_output(['./pair','review'],cwd=work)
    assert review==(here/'review.jsonl').read_bytes(), 'review inputs differ from stock'
    count=2000 if mode=='quick' else 1_000_000
    result=json.loads(subprocess.check_output(['./pair',str(count)],cwd=work))
    assert min(result['inputs'].values())>=count
    result['review_vectors']=len(review.splitlines())
    if mode!='quick': result['controls']=probe(cmd)
    return result
