"""Vary K's actual answers with fixed inputs and unmodified adapters."""
import json, os, shutil
from pathlib import Path

def probe(source,laser,work,cargo,run):
    expected={
        'ao_lossy': ('a�','a?'),
        'ao_view_text': ('invalid utf-8 sequence of 1 bytes from index 1; supply UTF-8',
                         'invalid utf-8 sequence of 1 bytes from index 1; probe'),
        'ao_sheet': ('0','1'),
        'ao_response': ('timeout','refused'),
        'ao_header_error': ("the carrier's headers do not decode; answer them as encode_headers writes them",'probe'),
    }
    changes={
        'ao_lossy':(r'b"\xef\xbf\xbd"','b"?"'),
        'ao_view_text':('b"; supply UTF-8"','b"; probe"'),
        'ao_sheet':('if ending==0: return 0','if ending==0: return 1'),
        'ao_response':('if status== -2: return 2','if status== -2: return 3'),
        'ao_header_error':(expected['ao_header_error'][0],'probe'),
    }
    for name,(old,new) in changes.items():
        start=source.index('pub fn '+name+'(')
        end=source.index('\n@export_abi',start)
        body=source[start:end]
        assert body.count(old)==1,name
        source=source[:start]+body.replace(old,new)+source[end:]
    (work/'challenge.lsrk').write_text(source)
    built=json.loads(run(laser,'build','challenge.lsrk','--release','--lean','--static-lib','abi/libchallenge.a','--json'))
    assert built['ok']
    actual=[]
    for library in ['origin','challenge']:
        cargo('rustc','--example','ao_probe','--','-L',work/'abi','-lstatic='+library)
        rows=run(work.parent/'debug/examples/ao_probe').splitlines()
        actual.append(dict(line.split(' ',1) for line in rows))
    results={name:tuple(a.get(name) for a in actual) for name in expected}
    wrong={name:v for name,v in results.items() if v!=expected[name]}
    assert not wrong, ('adapter did not propagate K results',wrong)
    # Recreate B1 in scratch. The wrappers invoke the real adapters,
    # discard the result and substitute Rust's answer independently.
    original=Path(os.environ['AO_ORACLE'])
    seed=work/'discard'
    (seed/'adapter').mkdir(parents=True,exist_ok=True)
    for file in ['lossy.rs','utf8.rs','completion.rs']:
        shutil.copy(original/'adapter'/file,seed/'adapter'/file)
    for file,name,body in [
        ('lossy.rs','lossy',"""
pub fn lossy(bytes:&[u8])->String {
    std::hint::black_box(real_lossy(bytes));
    String::from_utf8_lossy(bytes).into_owned()
}"""),
        ('utf8.rs','view_text',"""
pub fn view_text(bytes:&[u8])->Result<&str,String> {
    let _=std::hint::black_box(real_view_text(bytes));
    std::str::from_utf8(bytes).map_err(|e|format!("{e}; supply UTF-8"))
}""")]:
        path=seed/'adapter'/file
        path.write_text(path.read_text().replace('pub fn '+name+'(', 'pub fn real_'+name+'(',1)+body)
    try:
        os.environ['AO_ORACLE']=str(seed)
        cargo('rustc','--example','ao_probe','--','-L',work/'abi','-lstatic=challenge')
        seeded=dict(line.split(' ',1) for line in run(work.parent/'debug/examples/ao_probe').splitlines())
    finally:
        os.environ['AO_ORACLE']=str(original)
    refused=sorted(k for k,v in expected.items() if seeded[k]!=v[1])
    assert refused==['ao_lossy','ao_view_text'],seeded
    assert all(seeded[k]==expected[k][0] for k in refused)
    return dict(pairs=results,discarded_results_refused=refused)
