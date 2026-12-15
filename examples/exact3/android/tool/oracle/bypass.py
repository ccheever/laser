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
    return dict(rejected=[] if adapter_only else names,adapter_calls=switches)
