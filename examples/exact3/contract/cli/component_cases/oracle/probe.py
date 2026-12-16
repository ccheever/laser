"""Compare exact encodings and refusals. Exercise each Rust entry in isolation."""
import gzip, hashlib, json, re, shutil, subprocess
from pathlib import Path

entries = {
    'compile':'cli_component_request',
    'compile_inline':'cli_component_request',
    'compile_at_tier':'cli_component_request',
    'compile_path_source_all':'cli_component_errors',
    'component_code_costs':'cli_source_map_component_code_costs',
}

def controls(work,tree,original):
    # These injections live only in a third, disposable build after the suites.
    src=tree/'contract/cli/src'
    installer=(Path(__file__).parent/'adapter/install.py').read_text()
    installed=set(re.findall(r"lib=replace_fn\(lib,'(\w+)'",installer))
    costs=(src/'component_costs.rs').read_text()
    installed.update(re.findall(r'pub fn (\w+)\(',costs))
    assert installed==set(entries),installed
    for entry in entries:
        cost=entry=='component_code_costs'
        path='component_costs.rs' if cost else 'lib.rs'
        old=(original/'contract/cli/src'/path).read_text()
        changed=(src/path).read_text()
        def start(text):
            return text.index('{',text.index('pub fn '+entry+'('))+1
        a=start(old)
        b=old.index('\n    }' if cost else '\n}',a)
        at=start(changed)
        bypass='\nif std::env::var("COMPONENT_FAULT").as_deref()==Ok("bypass") { return {\n'+old[a:b]+'\n}; }\n'
        (src/path).write_text(changed[:at]+bypass+changed[at:])
    costs=(src/'component_costs.rs').read_text()
    (src/'component_costs.rs').write_text('use std::collections::{BTreeSet,BTreeMap};\n'+costs)
    for module in ['component','loans']:
        code=(work/'abi'/(module+'.rs')).read_text()
        for fn in sorted(set(entries.values())):
            if 'pub fn '+fn+'(' not in code: continue
            at=code.index('    Ok(out_ret)',code.index('pub fn '+fn+'('))
            value='2' if fn=='cli_component_request' else '0'
            code=code[:at]+f'''
    if let Some(log)=std::env::var_os("COMPONENT_WITNESS") {{
        std::fs::write(log,"{fn}").unwrap();
        if std::env::var("COMPONENT_FAULT").as_deref()==Ok("replace") {{
            return Ok({value});
        }}
    }}
'''+code[at:]
        (work/'abi'/('probe_'+module+'.rs')).write_text(code)
    link=(work/'link.rs').read_text().replace('abi/','abi/probe_')
    (work/'observed.rs').write_text(link)
    subprocess.run(['rustc','--crate-type=rlib','--crate-name=cli_k','--edition=2024','-O',
                    'observed.rs','-L','native=.','-lstatic=component','-lstatic=costs','-o','libcli_k.rlib'],cwd=work,check=True)

def probe(stage,root,work,tree,original,env):
    path=tree/'contract/cli/tests/component_probe.rs'
    if stage=='controls': controls(work,tree,original)
    shutil.copy(root/'oracle/probe.rs',path)
    command=['cargo','test','--offline','--locked','-p','contract','--test','component_probe',
             '--no-run','--message-format=json']
    try:
        data=subprocess.check_output(command,cwd=tree,env=env,text=True)
    except subprocess.CalledProcessError as exc:
        print('\n'.join(json.loads(l)['message']['rendered'] for l in exc.output.splitlines()
                         if l.startswith('{') and json.loads(l).get('reason')=='compiler-message')[-3500:])
        raise
    finally:
        path.unlink()
    exe,=[a['executable'] for a in map(json.loads,data.splitlines()) if a.get('executable') and a['target']['name']=='component_probe']
    if stage=='controls':
        result={}
        for entry,fn in entries.items():
            result[entry]={}
            for fault in ['none','bypass','replace']:
                log=work/'witness'
                log.unlink(missing_ok=True)
                e=dict(env,COMPONENT_ENTRY=entry,COMPONENT_WITNESS=str(log),COMPONENT_FAULT=fault)
                run=subprocess.run([exe,'--exact','component_entry'],cwd=tree,env=e,stdout=subprocess.PIPE,text=True)
                seen=log.read_text() if log.exists() else ''
                assert (run.returncode,seen)==({'none':0,'bypass':0,'replace':101}[fault],'' if fault=='bypass' else fn),run.stdout[-1200:]
                result[entry][fault]=dict(exit=run.returncode,observed=seen)
        print('adapter controls',len(result),'bypasses and',len(result),'replacements refused')
        return result
    inputs=[(e[0],e[1]) for _,e in map(json.loads,gzip.open(root/'oracle/trace.jsonl.gz'))
            if e[0] in ('pair','front','compile','all','costs','warned','widget')]
    (work/'probe.json').write_text(json.dumps(inputs))
    output=work/(stage+'.bin')
    e=dict(env,COMPONENT_WORK=str(work),COMPONENT_ROWS=str(output))
    if stage=='adapted':
        capture=work/'costs.jsonl'
        capture.unlink(missing_ok=True)
        e['COMPONENT_COSTS']=str(capture)
    subprocess.run([exe,'--exact','component_corpus'],cwd=tree,env=e,check=True)
    data=output.read_bytes()
    count=cursor=0
    while cursor<len(data):
        size=int.from_bytes(data[cursor:cursor+8],'little')
        assert size>0
        cursor+=8+size
        count+=1
    assert cursor==len(data) and count==sum(1 if k in ('compile','all','costs') else 2 for k,_ in inputs)
    assert data==(work/'stock.bin').read_bytes(),'encoded plans, diagnostics or costs diverged'
    return dict(command=' '.join(command),test='component_corpus',sources=len(inputs),
                observations=count,sha256=hashlib.sha256(data).hexdigest())
