"""Private Rust fragments and their runtime K replacements, one group at a time."""
import csv
import hashlib
import itertools
import json
import os
from pathlib import Path
import re
import runpy
import sys
import tempfile

if sys.argv[-1]=='mutant':
    temp=tempfile.TemporaryDirectory()
    os.environ['CARGO_TARGET_DIR']=temp.name
    os.environ.setdefault('RUST_TREE',temp.name)
import run
import integrate
import links
import mutations

group=Path(sys.argv[1])
oracle=group/"oracle"
work=run.work
evidence=run.evidence
cases={}
patches=[]
support=[]
deps=[]


def source(file):
    return (run.reference/'file-host'/file).read_text()


def extract(file,start,end):
    text=source(file)
    i=text.index(start)
    return text[i:text.index(end,i)]


def change(file,old,new):
    patches.append((file,old,new))


def case(name,file,expr,args,samples,*,before='',answer=None,replace=None,generated=''):
    """Use the actual expression from the pinned file unless projecting a Rust enum."""
    params,ret=signatures[name]
    fields=', '.join(f'{k}: {t}' for k,t in params)
    ref=f'fn rust_{name}({fields})->{ret} {{ {before}\n{answer or expr}\n}}'
    call=f'crate::fh_calls::{name}({args})'
    if expr:
        change(file,expr,(replace or 'CALL').replace('CALL',call))
    cases[name]=(params,ret,ref,list(samples),generated)


def setup():
    global signatures
    files=[Path(p) if p.startswith('vendor/') else group/p
           for p in (group/'join.txt').read_text().splitlines()]
    if group.name=='store':
        deps.append(next(line for line in Path('vendor/api/store.lsrk').read_text().splitlines()
                         if line.startswith('const SAPI_ENTRY_HEADER_BYTES:')))
    raw='\n'.join(p.read_text() for p in files)
    signatures={}
    for name,params,ret in re.findall(r'^pub fn (fh_\w+)\((.*)\) -> (\w+):',raw,re.M):
        params=params.replace('Slice[u8]','&[u8]')
        signatures[name]=[tuple(p.split(': ')) for p in params.split(', ')],ret
    if sys.argv[-1]!='mutant':
        runpy.run_path(str(oracle/'adapter'/'cases.py'),init_globals=globals())
        assert cases.keys()==signatures.keys(),cases.keys()^signatures.keys()
    extras=oracle/'imports.txt'
    if extras.is_file():
        for line in extras.read_text().splitlines():
            path,name=line.split()
            text=Path(path).read_text()
            start=text.index('fn '+name+'(')
            deps.append(text[start:text.index('\n\n',start)])
    raw='\n'.join(deps+[raw])
    modules=re.findall(links.IMPORT,raw,re.M)
    if modules:
        headers=[m[0] for m in re.finditer(links.IMPORT,raw,re.M)]
        raw='\n'.join(headers)+'\n'+re.sub(links.IMPORT,'',raw,flags=re.M)
    digest,linked=links.stage(raw,work)
    evidence.update(group=str(group),sources=list(map(str,files))+linked,sha256=digest)
    return raw


def values(inputs):
    return ','.join(('&'+str(list(n)) if isinstance(n,bytes) else str(n).lower()) for n in inputs)


def check_code(rows):
    tests=[]
    for i,line in enumerate(rows):
        name,*fields=line.split()
        params,ret=signatures[name]
        assert len(params)==len(fields)-1
        args=[]
        for (k,t),v in zip(params,fields):
            if t=='&[u8]':
                v='b"'+''.join(f'\\x{b:02x}' for b in bytes.fromhex(v[1:]))+'"'
            args.append(k+': '+v)
        expr=f"{name}({', '.join(args)})=={fields[-1]}"
        if i%8==0:
            tests.append(f'@export_abi\npub fn test_fh_group_{i}() -> bool:\n\tfacets fuel\n\treturn '+expr)
        else:
            tests[-1]+=' and '+expr
    if group.name=='store':
        tests.append(ledger()['tests'](len(rows)))
    return '\n'.join(tests)+'\n'


def ledger():
    return runpy.run_path(str(oracle/'ledger.py'))


def line_for(name,params):
    args=','.join(f'hex({k})' if t=='&[u8]' else k for k,t in params)
    return 'format!("'+name+' {}'*len(params)+'",'+args+')'


def driver():
    # Instrument the generated binding, downstream of the handwritten call.
    # A skipped dispatch cannot satisfy the independent hit assertion.
    binding=work/'host.rs'
    text=binding.read_text()
    text+="""
thread_local! {
    pub static HIT: std::cell::Cell<&'static str> = const { std::cell::Cell::new("") };
    pub static SPOIL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    pub static OMIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
"""
    helper='fn hex(b:&[u8])->String {let mut s=String::from("x"); for n in b {s.push_str(&format!("{n:02x}"));} s}\n'
    bridge=[helper]
    rust=[helper]+support
    main=[]
    controls=[]
    for name,(params,ret,ref,samples,generated) in cases.items():
        start=text.index('pub fn '+name+'(')
        pos=text.index('{',start)+1
        text=text[:pos]+f'\n    if crate::OMIT.get() {{ return Ok(Default::default()); }}\n'+text[pos:]
        pos=text.index('    Ok(out_ret)',pos)
        text=text[:pos]+f'    crate::HIT.set("{name}");\n    if crate::SPOIL.get() {{ out_ret = !out_ret; }}\n'+text[pos:]
        fields=', '.join(f'{k}: {t}' for k,t in params)
        args=', '.join(k for k,t in params)
        line=line_for(name,params)
        bridge.append(f"""
pub fn {name}({fields})->{ret} {{
    fh_k::HIT.set("");
    let answer = fh_k::{name}({args}).unwrap();
    assert_eq!(fh_k::HIT.get(), "{name}", "omitted K entry {name}");
    thread_local! {{ static SEEN: std::cell::Cell<bool> = const {{std::cell::Cell::new(false)}}; }}
    if !SEEN.replace(true) {{
        if let Some(dir)=std::env::var_os("FH_CAPTURE") {{
            let thread=std::thread::current();
            let id=format!("{{}}-{{:?}}-{name}",std::process::id(),thread.id());
            std::fs::write(std::path::Path::new(&dir).join(id),
                format!("{{}}\\n{{}} {{}}",thread.name().unwrap_or(""),{line},answer)).unwrap();
        }}
    }}
    answer
}}
""")
        rust.append(ref)
        rust.append(f"""
fn compare_{name}({fields}, save:bool) {{
    let expected=rust_{name}({args});
    let got=fh_calls::{name}({args});
    assert_eq!(got,expected,"answer mismatch {{}}",{line});
    assert_eq!(fh_k::HIT.get(),"{name}");
    if save {{println!("{{}} {{}}",{line},expected);}}
}}
""")
        assert samples
        for sample in samples:
            assert len(sample)==len(params),(name,sample)
            main.append(f'compare_{name}({values(sample)},true);')
        controls.append(f'if omit=="{name}" {{fh_k::OMIT.set(true); fh_calls::{name}({values(samples[0])});return;}}')
        controls.append(f'if omit=="spoil_{name}" {{fh_k::SPOIL.set(true); compare_{name}({values(samples[0])},false);return;}}')
        if generated:
            main.append(f"""{{let mut count=0usize;
            for i in 0usize..1_000_000 {{
                seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                {generated}
                compare_{name}({args},false); count+=1;
            }} println!("generated {name} {{count}}");}}""")
    if group.name=='store':
        text=ledger()['instrument'](text)
    binding.write_text(text)
    (work/'fh_calls.rs').write_text('\n'.join(bridge))
    (work/'compare.rs').write_text('\n'.join(['mod fh_calls;']+rust+
        ['fn main(){let omit=std::env::args().nth(1).unwrap_or_default();let mut seed=0xf167ac38ee39643au64;']+controls+main+['}']))
    extern=integrate.bindings(work,run.run,'rung2')
    run.run('rung2','rustc','--edition=2021','-O',*extern,'compare.rs','-o',work/'compare')
    output=run.run('rung2',work/'compare')
    generated={}
    rows=[]
    for line in output.splitlines():
        if line.startswith('generated '):
            _,name,count=line.split()
            generated[name]=int(count)
        else:
            rows.append(line)
    assert len(rows)==sum(len(c[3]) for c in cases.values())
    assert all(n>=1000000 for n in generated.values())
    evidence['rung2'].update(generated=generated,vectors=len(rows))
    for name in cases:
        # Exit codes alone cannot distinguish the intended assertion from a crash.
        import subprocess
        result=subprocess.run([work/'compare',name],capture_output=True,text=True,cwd=work)
        assert result.returncode and 'omitted K entry '+name in result.stderr,(name,result.stderr)
        evidence['rung2']['commands'].append('$CARGO_TARGET_DIR/fh/compare '+name+' (expect missing call)')
        evidence['rung2'].setdefault('omission_rejected',[]).append(name)
        # A hit alone is insufficient. Change the generated binding's
        # return after dispatch. The normal comparison must observe it.
        result=subprocess.run([work/'compare','spoil_'+name],capture_output=True,text=True,cwd=work)
        assert result.returncode and 'answer mismatch '+name+' ' in result.stderr,(name,result.stderr)
        evidence['rung2']['commands'].append('$CARGO_TARGET_DIR/fh/compare spoil_'+name+' (expect wrong answer)')
        evidence['rung2'].setdefault('answer_rejected',[]).append(name)
    return rows,extern


def compare_observed(rows,extern):
    # Observations select the inputs. Use only the pinned Rust expression
    # to compute expected results, independently of the integrated output.
    src=(work/'compare.rs').read_text().split('fn main(){let omit=')[0]
    body=[]
    for row in rows:
        name,*words=row.split()
        args=','.join('&'+str(list(bytes.fromhex(v[1:]))) if v.startswith('x') else v for v in words[:-1])
        body.append(f'compare_{name}({args},true);')
    (work/'captured.rs').write_text(src+'fn main(){'+'\n'.join(body)+'}\n')
    run.run('rung3','rustc','--edition=2021','-O',*extern,'captured.rs','-o',work/'captured')
    expected=run.run('rung3',work/'captured').splitlines()
    assert expected==rows, 'captured Rust and integrated K disagree'
    return expected


def integrate_group(extern):
    root=work/'integration'
    package=run.workspace(root)
    for file,old,new in patches:
        p=package/file
        src=p.read_text()
        assert src.count(old)==1,(file,old,src.count(old))
        p.write_text(src.replace(old,new))
    (package/'src/fh_calls.rs').write_bytes((work/'fh_calls.rs').read_bytes())
    with (package/'src/lib.rs').open('a') as stream:
        stream.write('\nmod fh_calls;\n')
    capture=work/'observed'
    capture.mkdir(exist_ok=True)
    for p in capture.iterdir(): p.unlink()
    os.environ['FH_CAPTURE']=str(capture)
    os.environ['RUSTFLAGS']=os.environ['RUSTDOCFLAGS']=' '.join(extern)
    os.environ['CARGO_TARGET_DIR']=str(work/'integrated-target')
    info=evidence['rung3']
    if group.name=='store':
        ledger()['capture'](work)
    for dependent in (False,True):
        integrate.suite(work,root,dependent,run.run,info)
    if group.name=='store':
        ledger()['observe'](work,root,run,info)
    records=[p.read_text().split('\n') for p in capture.iterdir()]
    hits={name:sum(line.startswith(name+' ') for _,line in records) for name in cases}
    assert all(hits.values()),hits
    info.update(observed=hits,tests_with_calls=len(set(t for t,_ in records)))
    (work/'calls.txt').write_text('\n'.join(sorted(t+' '+s for t,s in records)))
    return sorted({s for _,s in records})


def check(mode):
    raw=setup()
    vectors=oracle/'vectors.txt'
    if mode=='mutant':
        run.replay(raw,check_code(vectors.read_text().splitlines()),'mutant')
        return
    run.toolchain()
    run.build(raw)
    if group.name=='store':
        ledger()['audit'](work,run,mode=='record')
    rows,extern=driver()
    if group.name=='store':
        evidence['rung2']['vectors']+=evidence['rung2']['ledger']['snapshots']
    saved='\n'.join(rows)+'\n'
    if mode=='record':
        vectors.write_text(saved)
    assert saved==vectors.read_text(), 'oracle vectors changed'
    code=check_code(rows)
    run.replay(raw,code,'vectors')
    if mode=='record':return
    mutations.sweep(group,raw,[(oracle/'mutations.tsv',code,'reject_')],evidence,run.replay)
    if mode=='full':
        observed=compare_observed(integrate_group(extern),extern)
        evidence['rung3']['distinct_inputs']=len(observed)
        run.replay(raw,check_code(rows+observed),'replay')
        evidence['rung2']['observed_vectors']=len(observed)


if __name__=='__main__':
    mode=sys.argv[2] if len(sys.argv)>2 else 'full'
    assert mode in ('record','full','mutant','diff')
    try:
        check(mode)
    except Exception as err:
        evidence['failure']=str(err)
        raise
    finally:
        if mode=='full':
            (group/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
