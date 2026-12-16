"""One isolated binary. Each execution replaces one entry with the Rust body."""
import re, subprocess, os, sys
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from workspace import work,tool,tree,original
from suites import env
from adapter.install import install,base

# Line ranges in the pinned Rust. Each must match one adapter signature.
ranges={
    'captured_inputs':[(23,56),(58,66),(68,81),(83,388),(400,423),(425,444),
                       (710,728),(731,744),(747,755),(757,772),(774,858),(1019,1061),(1065,1090)],
    'clipboard':[(5,17),(19,27),(29,34),(36,121)],
    'sharing':[(4,6),(8,10),(14,38),(40,58),(69,105)],
}

def seed(module,entries):
    path=tool/'src/build'/(module+'.rs')
    raw=(original/'apple/tool/src/build'/path.name).read_text().splitlines(keepends=True)
    source=(base/path.name).read_text()
    entries_re=r'(?m)^( *)(pub(?:\(\w+\))? fn (\w+)\(([^{}]*?)\)[^{}]*?\{)'
    # Use the balanced signature prefix up to the first body brace.
    matches=list(re.finditer(entries_re,source))
    assert len(matches)==len(ranges[module]),(module,len(matches))
    edits=[]
    for m,(a,b) in zip(matches,ranges[module]):
        body=''.join(raw[a-1:b])
        name=m[3]
        assert 'fn '+name+'(' in body.splitlines()[0] and body.rstrip().endswith('}')
        entry=f'{module}.{name}.{a}'
        i=len(entries)
        entries.append(entry)
        args=[part.strip().split(':')[0].replace('mut ','') for part in m[4].split(',') if part.strip()]
        receiver=''
        if args and args[0] in ['self','&self']:
            args.pop(0)
            receiver='self.'
        elif m[1]: receiver='Self::'
        alias='reference_'+name
        probe=f'''
        let _entry=crate::capture_trace::enter({i});
        if std::env::var("CAP_BYPASS").as_deref()==Ok("{entry}") {{
            return {receiver}{alias}({", ".join(args)});
        }}
'''
        edits.append((m.start(),m.end(),body.replace('fn '+name+'(','fn '+alias+'(',1)+m[0]+probe))
    for a,b,text in reversed(edits): source=source[:a]+text+source[b:]
    if module=='captured_inputs': source+='\n'+''.join(raw[859:1018])
    path.write_text(path.read_text().replace((base/path.name).read_text(),source))

def probe():
    install()
    entries=[]
    for module in ranges: seed(module,entries)
    bridge=tool/'src/capture_bridge.rs'
    # The public re-export is another entry even when select is called directly.
    tag='clipboard.clipboard_writer.3'
    prefix='    select_writer(plan, manifest, true)'
    assert bridge.read_text().count(prefix)==1
    bridge.write_text(bridge.read_text().replace(prefix,f"""
    let _entry=crate::capture_trace::enter({len(entries)});
    if std::env::var("CAP_BYPASS").as_deref()==Ok("{tag}") {{
        return exact_apple_stamp::clipboard_writer(plan,manifest);
    }}
"""+prefix))
    entries.append(tag)
    generated=(work/'abi/capture.rs').read_text()
    traced,n=re.subn(r'(let st = unsafe \{ laser_at_.*?;)',r'\1 crate::capture_trace::observe();',generated)
    assert n>0
    # Corrupt only published answers. Never redirect the program counter,
    # falsify a bounds check, change a length or make a valid UTF-8 byte invalid.
    edits={
        'render':'if !dst.is_empty() { dst[0] ^= 1; }',
        'window':'if !dst.is_empty() { dst[0] ^= 1; }',
        'request':'words[0]=0;',
        'scan':'out_ret ^= 3;',
        'clock':'out_ret = !out_ret;',
        'refusal':'out_ret = if out_ret==0 {1} else {0};',
        'select_writer':'if out_ret<2 { out_ret ^= 1; }',
        **{k:'out_ret ^= 1;' for k in ['plan_inputs','dialogs','events','search']},
    }
    for fn,edit in edits.items():
        begin=traced.index('pub fn at_capture_'+fn+'(')
        end=traced.index('    Ok(out_ret)',begin)
        traced=traced[:end]+'    if crate::capture_trace::poison() { '+edit+' }\n'+traced[end:]
    (work/'traced.rs').write_text(traced)
    bridge.write_text(bridge.read_text().replace('/abi/capture.rs','/traced.rs'))
    shutil_path=tool/'src/capture_trace.rs'
    shutil_path.write_bytes((base/'trace.rs').read_bytes())
    with (tool/'src/lib.rs').open('a') as lib: lib.write('\nmod capture_trace;\n')
    build=tool/'src/build.rs'
    saved=build.read_bytes()
    path=tool/'src/build/capture_reference.rs'
    tests='\n'.join(Path('oracle/'+p+'.rs').read_text() for p in ['reference','clock','cases'])
    end=tests.index('    std::fs::write(')
    check='''
    let plan=contract::compile_path(&crate::root().join("apps/hello/app.contract")).unwrap();
    let manifest=serde_json::json!({});
    assert_eq!(clipboard::clipboard_writer(&plan,&manifest),exact_apple_stamp::clipboard_writer(&plan,&manifest));
    let missing=PathBuf::from(env!("CAP")).join("missing-parent").join("unwritable");
    assert!(!missing.exists());
    let mut args=vec![];
    assert!(clipboard::attach(&missing,"sdk","triple",&missing,&mut args,None).is_err());
    assert!(args.is_empty());
    let expected=std::fs::read(PathBuf::from(env!("CAP")).join("actual.tsv")).unwrap();
    if bytes!=expected {
        panic!("different adapter row {:?}", bytes.split(|&x|x==10).zip(expected.split(|&x|x==10)).position(|(a,b)|a!=b));
    }
    println!("CAP_MASK={}",crate::capture_trace::seen());
}
'''
    path.write_text(tests[:end]+check)
    build.write_bytes(saved+b'\n#[cfg(test)]\nmod capture_reference;\n')
    try:
        cmd=['cargo','test','--offline','--locked','-p','exact-apple-tool','--lib','--no-run','--message-format=json']
        with (work/'bypass.log').open('w') as log:
            p=subprocess.run(cmd,cwd=tree,text=True,stdout=subprocess.PIPE,stderr=log,env=env())
        import json
        messages=[json.loads(s) for s in p.stdout.splitlines() if s.startswith('{')]
        if p.returncode:
            errors=[m['message']['rendered'] for m in messages if m.get('message',{}).get('level')=='error']
            raise RuntimeError(''.join(errors)[:2600])
        binary=next(m['executable'] for m in messages if m.get('executable') and m['target']['name']=='exact_apple_tool')
        counts={}
        for i,name in enumerate(['']+entries):
            p=subprocess.run([binary,'capture_reference::capture_reference','--nocapture'],env=dict(env(),CAP_BYPASS=name),
                             cwd=tool,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            mask=re.search('CAP_MASK=(\\d+)',p.stdout)
            if p.returncode or not mask: raise RuntimeError(name+p.stdout[-1500:])
            missing=((1<<len(entries))-1)^int(mask[1])
            if missing!=(1<<(i-1) if i else 0): raise ValueError((name,[s for j,s in enumerate(entries) if missing&(1<<j)]))
            if name: counts[name]=missing
        poisoned=[]
        for i,name in enumerate(entries):
            p=subprocess.run([binary,'capture_reference::capture_reference','--nocapture'],
                             env=dict(env(),CAP_BYPASS='',CAP_POISON=str(1<<i)),
                             cwd=tool,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            if p.returncode!=101 or 'test result: FAILED' not in p.stdout:
                raise ValueError('ignored K result '+name+' '+p.stdout[-550:])
            poisoned.append(name)
        return dict(command=' '.join(cmd),entries=len(entries),refused=len(counts),missing=counts,wrong_answers=poisoned)
    finally:
        build.write_bytes(saved)
        path.unlink()
        shutil_path.unlink()
        install()

if __name__=='__main__':
    import json
    (work/'bypass.json').write_text(json.dumps(probe(),indent=2))
