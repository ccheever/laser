import os
from pathlib import Path
from vectors import literal

def harvest(work,run,libs):
    root=Path(os.environ['RUST_TREE'])/'web/src'
    src=(root/'lib.rs').read_text()
    body=src[src.index('let mut digest = Sha256::new();'):src.index('    if comparing.is_some()')]
    assert 'let hash = ' in body
    other=(root/'delivery.rs').read_text()
    frame=other[other.index('    digest.update'):other.index('    Ok(Some(canonical))')]
    (work/'frame.rs').write_text('{'+frame+'}')
    (work/'digest.rs').write_text('{'+body+'(router_key,hash)}')
    os.environ.update(DIGEST_BODY=str(work/'digest.rs'),DELIVERY_FRAME=str(work/'frame.rs'))
    run('rustc','oracle/identity.rs','--edition=2021',*libs,'-o',work/'identity')
    return run(work/'identity')

def tests(stage):
    rows=Path('oracle/identity.tsv').read_text().splitlines()
    stage['identity_vectors']=len(rows)
    result=[]
    for row in rows:
        f,want=row.split()
        flag=lambda mask:str(bool(int(f)&mask)).lower()
        wasm='wasm' if int(f)&32 else ''
        result.append(f'''
pub fn test_web_publication_identity_{f}() -> bool:
	var d: FixedArray[u8, 96]=fixed_new()
	var e: FixedArray[u32, 4]=fixed_new()
	e[0]=8
	e[1]=10
	e[2]=11
	e[3]=13
	let n=web_publication_identity(data: b"app.json{{}}b\\x80\\x00", ends: e.as_slice(), assets: b"assets", wasm: b"{wasm}", plan: b"\\x00\\x01\\xff", delivery: b"{{}}", fragment: b"mount", development: {flag(1)}, session: {flag(2)}, has_delivery: {flag(4)}, agent: {flag(8)}, mounted: {flag(16)}, edit dst: d.as_mut_slice())
	return n==96 and d.as_slice().eq_at(0,{literal(want)})
''')
    return ''.join(result)
