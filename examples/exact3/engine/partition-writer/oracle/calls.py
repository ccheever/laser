"""Record one successful generated ABI call per process, then challenge each entry."""
import json, os, re, shutil, subprocess
from pathlib import Path as P

def entries():
    names=set(re.findall(r'ffi::(pw_\w+)\(', '\n'.join(
        p.read_text() for p in P('oracle/adapter').rglob('*.rs'))))

    expected=set(P('oracle/entries').read_text().split())
    assert names==expected, sorted(names^expected)
    return expected

def instrument(base):
    hits=base/'hits'
    if hits.exists():shutil.rmtree(hits)
    hits.mkdir()
    abi=base/'abi'
    src=(abi/'writer.rs').read_text()
    names=set()
    def probe(m):
        start,name,args,body=m.groups()
        names.add(name)
        params=[s.split(': ')[0] for s in args.split(', ') if s]
        modified=[s.split(': ')[0] for s in args.split(', ') if '&mut' in s]
        def snapshot(fields):
            return 'format!("['+','.join(['{:?}']*len(fields))+']"'+''.join(', '+p for p in fields)+')'
        assert 'unsafe { laser_'+name+'(' in body
        return start+'''
    static SEEN: std::sync::Once = std::sync::Once::new();
    let pw_before = if SEEN.is_completed() {None} else {Some('''+snapshot(params)+''')};
'''+body+'''
    if let Some(input) = pw_before {
        SEEN.call_once(|| {
            let path=std::path::PathBuf::from(std::env::var_os("PW_HITS").unwrap())
                .join(format!("{}-''' +name+'''", std::process::id()));
            std::fs::write(path, format!("[{},{}]", input, '''+snapshot(['out_ret']+modified)+''')).unwrap();
        });
    }
    Ok(out_ret)'''
    src=re.sub(r'(pub fn (pw_\w+)\(([^)]*)\) -> Result<\w+, LaserError> \{)([^}]*?\{[^\n]*?\n    LaserError::from_status\(st\)\?;)\n    Ok\(out_ret\)',probe,src)
    assert entries()<=names,sorted(entries()-names)
    (abi/'observed.rs').write_text(src)
    return hits

def observed(directory):
    return {p.name.split('-',1)[1]:p for p in sorted(directory.rglob("*-pw_*"))}

def verify(base,commands):
    # Reuse actual typed inputs, including pre-call values of mutable slices.
    # An early default can equal the answer. Require the post-FFI record too.
    paths=observed(base/'hits')
    assert set(paths)==entries(), sorted(set(paths)^entries())
    source=(base/'abi/observed.rs').read_text()
    cases=[]
    for name,p in sorted(paths.items()):
        before,after=json.loads(p.read_text())
        params=re.search(r'pub fn '+name+r'\(([^)]*)\)',source)[1]
        params=params.split(', ') if params else []
        assert len(params)==len(before)
        args=[]
        for arg,value in zip(params,before):
            borrow='&mut ' if '&mut' in arg else '&' if '&' in arg else ''
            args.append(borrow+json.dumps(value))
        cases.append(f'''#[test] fn check_{name}() {{
            let _=ffi::{name}({','.join(args)}).unwrap();
            let file=std::path::PathBuf::from(std::env::var_os("PW_HITS").unwrap())
                .join(format!("{{}}-{name}",std::process::id()));
            assert!(file.is_file(),"K skipped at {name}");
        }}''')
    for fault in [False,True]:
        folder=base/('skipped' if fault else 'normal')
        if folder.exists():shutil.rmtree(folder)
        folder.mkdir()
        code=source
        if fault:
            code=code.replace('    static SEEN:', '    return Ok(Default::default());\n    static SEEN:')
        src=folder/'challenge.rs'
        src.write_text('#![allow(unreachable_code,unused_variables)]\n'+code+'\n'+'\n'.join(cases))
        binary=folder/'challenge'
        cmd=['rustc','--edition=2021','--test',str(src),'-L',str(base),'-l','static=pw','-o',str(binary)]
        commands+=[(' '.join(cmd)).replace(str(base),'$BUILD'),str(binary).replace(str(base),'$BUILD')+' --test-threads=1']
        subprocess.run(cmd,check=True)
        result=subprocess.run([binary,'--test-threads=1'],env=dict(os.environ,PW_HITS=str(folder)),
                              stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (folder/'results.log').write_text(result.stdout)
        if fault:
            assert result.returncode!=0 and set(re.findall(r'K skipped at (pw_\w+)',result.stdout))==set(paths),result.stdout[-400:]
        else:
            assert result.returncode==0,result.stdout[-400:]
            for name,path in paths.items():
                actual,=[f for f in folder.glob('*-'+name)]
                assert json.loads(actual.read_text())==json.loads(path.read_text()),name
    return dict(observed=sorted(paths),early_returns_refused=len(paths))
