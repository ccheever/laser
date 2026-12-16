"""Challenge every generated native return path, including a post-call substitution."""
import json, os, re, subprocess
from pathlib import Path
from stage import work

def controls(run, stage):
    abi=(work/'webbindings.rs').read_text()
    pattern=r'^pub fn (web_binding\w+)\(([^)]*)\) -> Result<(\w+), LaserError> \{\n.*?^\}'
    matches=list(re.finditer(pattern,abi,re.M|re.S))
    entries={m[1]:([a.split(': ')[1] for a in m[2].split(', ')],m[3]) for m in matches}
    assert entries and set(entries)==set(stage['bypass_rejected'])
    file=work/'calls.json'
    file.write_text(json.dumps(entries))
    count=run('node','oracle/wasm.mjs',work/'webbindings.wasm',env=dict(os.environ,WEB_CAPTURE=str(file)))
    assert int(count)==stage['wasm_calls']
    rows=json.loads(file.read_bytes())
    assert rows.keys()==entries.keys()
    cases=[]
    def literal(x):
        if isinstance(x,bool): return 'true' if x else 'false'
        return str(x)
    for m in matches:
        name=m[1]
        args,answer=rows[name]
        types,ret=entries[name]
        assert len(types)==len(args)
        params=[]
        for t,x in zip(types,args):
            if t.startswith('&'):
                params.append(t.split('[')[0]+'['+','.join(map(literal,x))+']')
            else:
                params.append(literal(x))
        value=literal(answer)
        mask='true' if ret=='bool' else '1'
        # Keep the FFI call intact. A changed native answer must travel
        # through the Rust return path, even when the stock answer is known.
        assert m[0].count('Ok(out_ret)')==1
        changed=m[0].replace('Ok(out_ret)',f'''if std::env::args().nth(2).as_deref() != Some("normal") {{
        out_ret ^= {mask};
    }}
    if std::env::args().nth(2).as_deref() == Some("replace") {{return Ok({value})}}
    Ok(out_ret)''')
        abi=abi.replace(m[0],changed)
        cases.append(f'''"{name}" => {{
            let got=adapter::{name}({','.join(params)}).unwrap();
            let reference: {ret}={value};
            let want=if mode=="normal" {{reference}} else {{reference ^ {mask}}};
            if got!=want {{std::process::exit(9)}}
        }}''')
    (work/'challenge.rs').write_text(abi)
    driver=work/'control.rs'
    driver.write_text('''mod adapter { include!(env!("ADAPTER")); }
fn main() {
    let mode=std::env::args().nth(2).unwrap();
    match std::env::args().nth(1).unwrap().as_str() {
'''+',\n'.join(cases)+', _=>unreachable!() } }\n')
    binary=work/'control'
    run('rustc','--edition=2021','-O',driver,'-L',work,'-lstatic=webbindings','-o',binary,
        env=dict(os.environ,ADAPTER=str(Path('oracle/adapter/lib.rs').resolve()),BINDINGS=str(work/'challenge.rs')))
    stage['native_return_controls']=[]
    for name in entries:
        for mode,expected in [('normal',0),('challenge',0),('replace',9)]:
            result=subprocess.run([binary,name,mode])
            assert result.returncode==expected,(name,mode,result.returncode)
        stage['native_return_controls'].append(name)
    stage['commands'].append('$TMPDIR/control <each generated binding> {normal,challenge,replace}')

def targets(run):
    cases=json.loads(Path('oracle/target-pairs.json').read_bytes())
    pairs=work/'pairs.rs'
    pairs.write_text('&['+',\n'.join(f'({arm},&{code},{int.from_bytes(bytes(value[1:]),"little")})'
                                    for _,_,code,_,value,_,arm in cases)+']')
    driver=work/'target-probe'
    run('rustc','--edition=2021','-O','oracle/target_probe.rs','-L',work,'-lstatic=webbindings','-o',driver,
        env=dict(os.environ,BINDINGS=str(work/'webbindings.rs'),PAIRS=str(pairs)))
    arch,native,total=run(driver).split()
    return dict(arch=arch,native=int(native),vectors=int(total))
