"""Challenge each boundary, including a right-answer return before the FFI."""
import hashlib, os, re, subprocess
from pathlib import Path
from adapter.install import command, server

# Rust-side results of the fixed witnesses, including their observable
# output loans. These faults deliberately pass the ordinary answer check.
answers={
    'cl_anatomy_slot_slot_chains_from_ir':'chains[0]=0;index[0]=7;index[1]=0;4294967297',
    'cl_anatomy_slot_check_slots':'selected[0]=1;0',
    'cli_fs_profiled':'true','cli_fs_refusals':'ids[0]=0;1',
    'cli_fs_counted':'let v=b": 0 tokens, 0 axes (0 tuples): checked\\n"; dst[..v.len()].copy_from_slice(v);v.len() as i64',
    'forma_format':'dst[..8].copy_from_slice(b"forma t\\n");8',
    'forma_lines':'1',
    'forma_parse':'for (j,v) in [21u32,1,1,1,1].iter().enumerate(){dst[4*j..4*j+4].copy_from_slice(&v.to_le_bytes())}dst[20]=116;21',
    'cli_fs_leaf':'1','cli_fs_path_key':'dst[0]=1;1',
    'cli_fs_ir_plan':'3','cli_fs_eval':'1',
    'cli_forma_run':'ids[0]=1;ids[1]=2;11',
    'cli_fs_modes':'rows.copy_from_slice(&[0,1,3]);1',
    'cli_forma_design':'2', 'cli_fs_fold':'5','cli_fs_format':'1',
    'cli_forma_admission':'true','cli_forma_admission_with_overlay':'10',
    'cli_forma_svgs':'ids[0]=0;1',
    'cli_forma_serve_run':"state.copy_from_slice(&[1,0,2]);line[0]=b'a';1",
    'cli_fs_protocol':'dst[..10].copy_from_slice(b"forma/1.18");10',
    'cli_fs_route':'1',
    'cli_digest':'dst[..64].copy_from_slice(b"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");64',
    'cli_fs_stale':'stale[0]=0;1', 'cli_fs_issued':'order[0]=1;0',
    'cli_forma_known':'1','cli_forma_known_under':'2','cli_fs_commit':'4',
    'cli_fs_journal':'dst[..14].copy_from_slice(b"{\\"renames\\":[]}");14',
    'cli_fs_recover':'4',
    'start':'true', 'writer':'1','issue':'7','select':'1','vacant':'1',
    'append':'true','read_part':'1',
}

def source(rust):
    return command((rust/'src/forma.rs').read_text())+server((rust/'src/forma_serve.rs').read_text())

def seal(s):
    return hashlib.sha256(s.encode()).hexdigest()

def verify(work,rust,run,report):
    text=source(rust)
    # A call with a discarded result plus a Rust recomputation is also
    # a substitution. Bind this audit to the actual staged callers.
    assert seal(text)==Path('oracle/callers.sha256').read_text().strip(), 'adapter changed: review call sites'
    ordinary=set(re.findall(r'(?:fs_ffi|k)::(cli_\w+)\(',text))
    owner=set(re.findall(r'\b(?:history|h)\.(\w+)\(',text))-{'create','destroy'}
    assert owner==set(re.findall(r'^\tfn (\w+)\(',Path('history.lsrk').read_text(),re.M)),owner
    # The old queue kernel runs inside the history owner.
    assert 'cli_fs_issued(' in Path('history.lsrk').read_text()
    ordinary.add('cli_fs_issued')
    grammar=set(re.findall(r'k::(forma_\w+)\(',(work/'convert.rs').read_text()))
    slots=set(re.findall(r'k::(cl_\w+)\(',(work/'slots.rs').read_text()))
    names=sorted(ordinary|owner|grammar|slots)
    assert set(names)==set(answers),set(names)^set(answers)
    for label,file,entries in [('controlled','abi/server.rs',ordinary),('owned','history_abi/history.rs',owner),('selector','chain_abi/chains.rs',slots),('parser','design_abi/design.rs',grammar)]:
        abi=(work/file).read_text()
        for name in sorted(entries):
            pattern=r'(pub fn (?:r#)?'+name+r'\(.*?\)\s*->\s*Result<[^{}]*>\s*\{)'
            body='\nif cfg!(skip="'+name+'"){return Ok({'+answers[name]+'});}\n'
            body+='if crate::BYPASS.get()=="'+name+'"{return Ok(Default::default());}\n'
            abi,n=re.subn(pattern,lambda m:m[1]+body,abi,count=1,flags=re.S)
            assert n==1,name
        (work/(label+'.rs')).write_text(abi)
    (work/'bindings.txt').write_text('\n'.join(names))
    (work/'control.rs').write_text('thread_local! { static BYPASS:std::cell::Cell<&\'static str>=std::cell::Cell::new(""); }\n'+Path('oracle/control.rs').read_text())
    cmd=['rustc','-Awarnings','--edition=2021','control.rs','-L','.','-lstatic=server','-lstatic=history','-lstatic=design','-lstatic=chains','-o','control']
    run(2,*cmd)
    out=run(2,'./control')
    assert out.splitlines()==['refused '+n for n in names],out
    report['binding_bypasses_refused']=names
    refused=[]
    for name in names:
        build=cmd+['--cfg','skip="'+name+'"']
        subprocess.run(build,cwd=work,check=True)
        result=subprocess.run(['./control',name],cwd=work,text=True,capture_output=True)
        assert result.returncode==19 and result.stderr.strip()=='substituted '+name, (name,result)
        refused.append(name)
    report['rust_substitutions']=dict(command=' '.join(cmd)+' --cfg skip="<entry>" && ./control <entry>',
        callers=seal(text),refused=refused)
    print('right-answer returns refused',len(refused))
