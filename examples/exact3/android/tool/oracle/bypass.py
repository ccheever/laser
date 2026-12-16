"""Isolate each real adapter call from the oracle's own calls to the same ABI."""
from pathlib import Path
import csv, re, subprocess, os

def adapter_ranges(driver):
    # Use the committed list, never derive required edges from the program
    # under test. Replacing a function body cannot shrink this list.
    locations={}
    for section in re.finditer(r'(?s)// BEGIN ADAPTER\n(.*?)// END ADAPTER',driver):
        for fn in re.finditer(r'(?ms)^(?:pub(?:\([^)]+\))? )?fn (\w+)\b.*?^}',section[1]):
            first=driver.count('\n',0,section.start(1)+fn.start())+1
            last=first+fn[0].count('\n')
            locations.setdefault(fn[1],[]).append((first,last))
    with open('oracle/adapter-calls.tsv') as records:
        expected=[(row['function'],row['binding']) for row in csv.DictReader(records,delimiter='\t')]
    assert expected and len(expected)==len(set(expected))
    for fn,name in expected:
        assert fn in locations, (fn,name)
    return expected,locations

def controls(work,cmd,run,adapter_only=False):
    raw=(work/'abi/android.rs').read_text()
    # Shorten loops only in this second binary. The unmodified control still
    # has to reproduce the entire committed vector file byte for byte.
    driver=(work/'parts.rs').read_text()
    driver=re.sub(r'0\.\.(?:1_000_000|1000000|83334) \{','0..64 {',driver)
    edges,ranges=adapter_ranges(driver)
    names=[]
    def instrument(match):
        name=match[1]
        names.append(name)
        tests=[f'skip == "{name}"']
        for fn,entry in edges:
            if entry!=name: continue
            sites=' || '.join(f'({a}..={b}).contains(&_line)' for a,b in ranges[fn])
            tests.append(f'(skip == "{fn}/{name}" && ({sites}))')
        # track_caller is applied to the generated binding, so an oracle
        # comparison outside an adapter's source lines cannot fire the switch.
        # The missing-path status is a well-formed argument-parser reply.
        # Success with zeroed offsets would panic before comparison.
        result='1' if name=='at_parse_args' else 'Default::default()'
        return '#[track_caller]\n'+match[0]+'''
    if let Ok(skip)=std::env::var("AT_SKIP") {
        let _line=std::panic::Location::caller().line();
        if '''+' || '.join(tests)+''' {
            eprintln!("skipped {skip}");
            return Ok('''+result+''')
        }
    }
'''
    code=re.sub(r'(?m)^pub fn (at_\w+|cl_plan_uses_native_views|cl_plan_uses_vectors|ms_assemble_android_manifest)\(.*? \{$',instrument,raw)
    assert names and len(names)==len(set(names))
    assert all(entry in names for _,entry in edges)
    (work/'switch.rs').write_text(code)
    (work/'controls.rs').write_text(driver)
    binary=work/'controls'
    run(*cmd[:7],'-o',binary,*cmd[9:],work/'controls.rs',env=dict(os.environ,AT_BIND=str(work/'switch.rs')))
    good=subprocess.run([binary],capture_output=True,text=True,env=dict(os.environ,AT_SKIP=''))
    assert not good.returncode and good.stdout==Path('oracle/parts.vec').read_text(),good.stderr
    switches=[fn+'/'+entry for fn,entry in edges]
    required=switches if adapter_only else names+switches
    killed=[]
    for name in required:
        trial=subprocess.run([binary],capture_output=True,text=True,timeout=30,env=dict(os.environ,AT_SKIP=name))
        if trial.returncode and 'skipped '+name+'\n' in trial.stderr and 'assertion' in trial.stderr:
            killed.append(name)
        else: print('undetected',name,trial.returncode,trial.stderr[-160:],flush=True)
    assert killed==required,sorted(set(required)-set(killed))
    answered=rust_answer_controls(work,cmd,run,driver,edges)
    return dict(rejected=[] if adapter_only else names,adapter_calls=switches,rust_answer=answered)

def rust_answer_controls(work,cmd,run,driver,edges):
    # R9 per adapter function: a build in which the function still calls K
    # but returns what the unmodified Rust body returns. The outputs then
    # match Rust everywhere, so only the edge controls can notice; each such
    # function must leave at least one of its edges undetected, which fails
    # the stage above. Functions whose Rust original is inline code with no
    # named body in the reference are listed as not generated.
    functions=sorted({fn for fn,_ in edges})
    absent=set()
    while True:
        code,made,skipped=rust_answer_source(driver,functions,absent)
        (work/'controls_rust.rs').write_text(code)
        binary=work/'controls_rust'
        try:
            run(*cmd[:7],'-o',binary,*cmd[9:],work/'controls_rust.rs',env=dict(os.environ,AT_BIND=str(work/'switch.rs')),stderr=subprocess.PIPE)
            break
        except subprocess.CalledProcessError as e:
            # A reference body that is not a function at the crate root.
            missing={(n,0) for n in re.findall(r'cannot find function `(\w+)` in the crate root',e.stderr or '')}
            missing|={(n,1) for n in re.findall(r'cannot find function `(\w+)` in module',e.stderr or '')}
            missing|={(n,1) for n,_ in missing if (n,0) in absent}
            if not missing or missing<=absent: raise
            absent|=missing
    refused=[]
    for fn in made:
        plain=subprocess.run([binary],capture_output=True,text=True,timeout=60,env=dict(os.environ,AT_SKIP='',AT_RUST=fn))
        undetected=[]
        for f,entry in edges:
            if f!=fn: continue
            name=f+'/'+entry
            trial=subprocess.run([binary],capture_output=True,text=True,timeout=60,env=dict(os.environ,AT_SKIP=name,AT_RUST=fn))
            if not (trial.returncode and 'skipped '+name+'\n' in trial.stderr and 'assertion' in trial.stderr):
                undetected.append(name)
        if undetected: refused.append(fn)
        else: print('rust answer not refused',fn,plain.returncode,flush=True)
    assert refused==made,sorted(set(made)-set(refused))
    return dict(functions=len(functions),generated=len(made),refused=len(refused),not_generated=skipped)

def rust_answer_source(driver,functions,absent):
    section=re.search(r'(?s)(mod adapted \{use super::\*;\n// BEGIN ADAPTER\n)(.*?)(// END ADAPTER)',driver)
    body=section[2]
    made,skipped=[],[]
    for fn in functions:
        m=re.search(r'(?ms)^(pub(?:\(crate\))? fn '+fn+r')(<[^>]*>)?\((.*?)\)( -> [^{]+)?\{$',body)
        outside=driver[:section.start()]+'\n'*driver.count('\n',section.start(),section.end())+driver[section.end():]
        reference=re.search(r'(?m)^(?:pub(?:\([a-z]+\))? )?fn '+fn+r'\b',outside)
        if not m or not reference or (fn,1) in absent:
            skipped.append(fn); continue
        # The crate root first; otherwise the module the body sits in.
        path='crate::'+fn
        if (fn,0) in absent:
            mods=re.findall(r'(?m)^mod (\w+)',outside[:reference.start()])
            if not mods: skipped.append(fn); continue
            path='crate::'+mods[-1]+'::'+fn
        params=m[3]
        args=[a.strip().split(':')[0].strip() for a in re.split(r',(?![^<]*>)',params) if ':' in a]
        call=', '.join(args)
        renamed=m[1]+'__k'+(m[2] or '')+'('+params+')'+(m[4] or ' ')+'{'
        wrapper=(m[1]+(m[2] or '')+'('+params+')'+(m[4] or ' ')+'{\n'
                 +'    let k = '+fn+'__k('+call+');\n'
                 +'    if std::env::var("AT_RUST").as_deref() == Ok("'+fn+'") { let _ = k; return '+path+'('+call+'); }\n'
                 +'    k\n}\n')
        body=body[:m.start()]+wrapper+renamed+body[m.end():]
        made.append(fn)
    return driver[:section.start(2)]+body+driver[section.end(2):],made,skipped
