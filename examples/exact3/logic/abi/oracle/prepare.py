def harness(oracle,abi):
    import shutil
    src=abi/'src'
    path=src/'lib.rs'
    code=path.read_text().split('#[cfg(test)]\nmod socket_tests;')[0]
    path.write_text(code+'\n#[cfg(test)]\n#[path="harvest/mod.rs"]\nmod harvest;\n')
    dst=src/'harvest'
    dst.mkdir(exist_ok=True)
    shutil.copy(oracle/'harvest.rs',dst/'mod.rs')
    shutil.copy(oracle/'adapter/fields.rs',dst)
    shutil.copy(oracle/'extra.rs',dst)
    shutil.copy(oracle/'expected.rs',dst)

def install(oracle,abi,work):
    import os,shutil
    for p in (oracle/'adapter').glob('*.rs'):
        shutil.copy(p,abi if p.name=='build.rs' else abi/'src')
    os.environ.update(LABI_BINDINGS=str(work/'bindings/logic.rs'),LABI_OWNER=str(work/'owner/state.rs'),LABI_LIBS=str(work))

def capture(abi):
    # Only the tracing build records the inputs to the K completion encoder.
    lib=abi/'src/lib.rs'
    code=lib.read_text().replace('let candidate = encode(mode, a)?;',
        'harvest::completion(mode,&a.f,&a.b); let candidate = encode(mode, a)?;')
    assert 'harvest::completion(' in code
    lib.write_text(code)
    with (abi/'src/harvest/mod.rs').open('a') as h:
        h.write('''
pub(super) fn completion(mode:u32,f:&[u64],b:&[u8]){
    record("C",mode,Fields{oversized:false,f:f.to_vec(),b:b.to_vec()},&[],"");
}
''')

def pair(reference,adapted):
    # Never use the observed reply as the expected answer. Each emitted
    # completion gets the next matching reference session publication.
    lines=reference.splitlines()
    result=[]
    extra=[]
    pending=None
    for line in adapted.splitlines():
        name,kind,mode,f,b,wire,err=line.split()
        if kind=='C':
            if name.startswith('harvest::tests::exported_buffers'):
                # export! bypasses the wrapper. metadata_reply records this wire.
                pending=(name,mode,f,b)
                continue
            assert pending is None
            pending=(name,mode,f,b)
            continue
        i=len(result)
        assert i<len(lines) and lines[i]==line,(i,lines[i][:160],line[:160])
        result.append(line)
        if pending and ((kind=='R' and mode in ['0','1']) or
                        (kind=='D' and mode=='2' and name.startswith('harvest::tests::exported_buffers'))):
            owner,enc,words,blob=pending
            assert owner==name and wire!='-'
            expected=lines[i].split()[5]
            extra.append(f'{owner} E {enc} {words} {blob} {expected} -')
            pending=None
    assert pending is None and len(result)==len(lines)
    return extra
