"""Witness calls made by each independent adapter process after its K call."""
import json, os, re, subprocess, tempfile
from pathlib import Path


def instrument(d, exports):
    seen=set()
    def mark(m):
        name=m[1]
        seen.add(name)
        return m[0]+'''
    if let Some(dir) = std::env::var_os("SCHEMA_HITS") {
        std::fs::write(std::path::Path::new(&dir).join("'''+name+'''"), b"1").unwrap();
        crate::challenge("'''+name+'''", dst, &mut out_ret);
    }'''
    text=(d/'schema.rs').read_text()
    pattern=r'(?m)^    let st = unsafe \{ laser_ms_(\w+)\(.*\n    LaserError::from_status\(st\)\?;'
    code,count=re.subn(pattern,mark,text)
    assert seen==exports and count==len(exports)
    (d/'witness.rs').write_text(code+'\n'+Path(__file__).with_name('probe.inc').read_text())


class MissingK(RuntimeError):
    pass


def observed(d, invoke, *args):
    # Neither a previous run, direct vector calls nor a different package
    # can populate this invocation's empty directory.
    with tempfile.TemporaryDirectory(dir=d,prefix='calls-') as tmp:
        os.environ['SCHEMA_HITS']=tmp
        try:
            result=invoke(*args)
        finally:
            del os.environ['SCHEMA_HITS']
        hits=sorted(p.name for p in Path(tmp).iterdir() if p.read_bytes()==b'1')
    return result,hits


def require_hits(label,hits):
    if not hits:
        raise MissingK(f'{label} returned without executing K')
    required=json.loads(Path(__file__).with_name("required.json").read_text())
    missing=set(required[label])-set(hits)
    if missing:
        raise MissingK(f'{label} skipped K entries {sorted(missing)}')
    print(label,'used',','.join(hits),flush=True)
    return hits


def test_binary(cargo,package):
    # Use Cargo's actual executable path, including relocatable toolchains.
    raw=cargo('test','--lib','-p',package,'--no-run','--message-format=json')
    artifacts=[json.loads(line) for line in raw.splitlines() if line.startswith('{')]
    exe,=[Path(a['executable']) for a in artifacts if a.get('executable') and
          a['target']['name']==package.replace('-','_') and a['profile']['test']]
    return exe


def perturb(d,cmd,cwd,name):
    with tempfile.TemporaryDirectory(dir=d,prefix='answer-') as tmp:
        changed=Path(tmp)/'changed'
        env=dict(os.environ,SCHEMA_CHALLENGE=name,SCHEMA_HITS=tmp,SCHEMA_CHANGED=str(changed),
                 RUST_BACKTRACE='0')
        p=subprocess.run(cmd,cwd=cwd,env=env,text=True,errors='replace',capture_output=True,timeout=600)
        assert (Path(tmp)/name).is_file(),(name,cmd,p.stderr[-280:])
        if not changed.is_file():
            return None
        assert changed.read_text()==name
        return p


def uses_answer(d,crate,surface_bin,surface,tests,calls,name):
    # A call marker alone proves neither consumption nor output sensitivity.
    # Require changed public observations or failure in an original test.
    if name in calls['surface']:
        p=perturb(d,[surface_bin],crate.parents[1],name)
        if p is not None and (p.returncode or p.stdout!=surface):
            return 'surface'
    for package,(binary,cwd) in tests.items():
        if name not in calls[package]:
            continue
        p=perturb(d,[binary,'--test-threads=1'],cwd,name)
        if p is not None and p.returncode and 'test result: FAILED' in p.stdout:
            return package
    raise MissingK(f'{name} returned a different answer with no observable effect')


def reader_answer(d,crate,cargo,name):
    (crate/'examples/reader_answer.rs').write_bytes(Path(__file__).with_name('reader_answer.rs').read_bytes())
    plain,hits=observed(d,cargo,'run','-q','-p','exact-module-schema','--example','reader_answer','--',name)
    assert name in hits and plain=='local/one\n',(name,hits,plain)
    exe=Path(os.environ['CARGO_TARGET_DIR'])/'debug/examples/reader_answer'
    p=perturb(d,[exe,name],crate.parents[1],name)
    assert p is not None and not p.returncode,(name,p and p.stderr[-240:])
    if p.stdout==plain:
        raise MissingK(f'{name} ignored the changed K package ID')
    assert p.stdout=='zocal/one\n',(name,p.stdout)
    return 'reader_answer'


def answer_gate(d,crate,cargo,surface,calls):
    tests={pkg:(test_binary(cargo,pkg),crate.parent/pkg.removeprefix('exact-module-'))
           for pkg in calls if pkg!='surface'}
    surface_bin=Path(os.environ['CARGO_TARGET_DIR'])/'debug/examples/surface'
    results={}
    for entry in sorted(set().union(*calls.values())):
        if entry.endswith('_from_toml'):
            results[entry]=reader_answer(d,crate,cargo,entry)
        else:
            results[entry]=uses_answer(d,crate,surface_bin,surface,tests,calls,entry)
    print('Observable K answers',len(results),flush=True)
    return results


def alias_control(d,crate,cargo,tests):
    # Reproduce fault B on the real public method. Its ordinary suite and
    # marker check still pass. The altered K package ID must now be invisible.
    lib=crate/'src/lib.rs'
    old=lib.read_text()
    needle='Ok(k::materialize(27,&value))'
    assert old.count(needle)==1
    lib.write_text(old.replace(needle,'let _=value; rust_toml::<Self>(text).map_err(|e| format!("module schema parse error: {e}"))')
                   +'\nuse toml::{from_str as rust_toml};\n')
    try:
        pkg='exact-module-schema'
        output,hits=observed(d,cargo,'test','--lib','-p',pkg)
        assert set(re.findall(r'test (\S+) \.\.\. ok',output))==set(tests)
        require_hits(pkg,hits)
        try:
            reader_answer(d,crate,cargo,"module_schema_from_toml")
        except MissingK as e:
            return str(e)
        raise AssertionError('alias fallback escaped the public reader challenge')
    finally:
        lib.write_text(old)


def binding_controls(d,dispatch,fresh,run):
    # One native build per ABI entry, populated with an actual pinned Rust
    # success. The same sensitivity test must reject every Rust substitution.
    template=Path(__file__).with_name('control.rs').read_text()
    refusals=[]
    for name,call in dispatch.items():
        _,data,_,answer=next(v for v in fresh if v[0]==name and v[2])
        binary=name=='materialize' or (name=='add_sources' and data[9]==7)
        (d/'control-answer').write_bytes(bytes.fromhex(answer) if binary else answer.encode())
        (d/'control-input').write_bytes(bytes(data))
        (d/'control.rs').write_text(template.replace('BINDING',call))
        run('rustc','--edition=2021','-Awarnings','--crate-name','control_'+name,
            'control.rs','--extern','schema_k='+str(d/'libschema_k.rlib'),
            '-Lnative='+str(d),'-o',d/'control')
        for bypass in (False,True):
            p=perturb(d,[d/'control']+(['rust'] if bypass else []),d,name)
            assert p is not None and p.returncode==(42 if bypass else 0),(
                name,bypass,p and p.returncode,p and p.stderr[-200:])
        refusals.append(name)
    print('Rust answer substitutions refused',len(refusals),flush=True)
    return refusals
