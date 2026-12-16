"""Record test-local Rust answers and replay projected fold graphs without Rust."""
import hashlib
import re
import shutil
import struct
from pathlib import Path
from link import prefix, import_records
from parity_report import parity_report

here=Path(__file__).parent
lower=here.parents[1]
vectors=here/'constants.tsv'

def library(work):
    shutil.copyfile(lower/'types.lsrk',work/'types.lsrk')
    return import_records(prefix(['cl_styles_fold','cl_styles_class_find','cl_styles_fold_next','cl_styles_fold_grow','CL_NONE']))

def capture(work,tree,laser,run,driver,source):
    (work/'fold.lsrk').write_text(source)
    run(laser,'build','fold.lsrk','--release','--lean','--static-lib','libfold.a','--emit-abi','abi')
    support=tree/'contract/lower/tests/support'
    for name in ('main_constant.rs','fold_cases.rs'):
        shutil.copyfile(support/name,work/name)
    test=(support/'constant_compatibility.rs').read_text()
    test=test.replace('#[test]\nfn ','pub fn ')
    test=test.replace('if actual != expected {',r'''println!("{expression:?}\t{}",expected.as_ref().map_or_else(
            || "-".into(), |text| format!("+{}",crate::hex(text.as_bytes()))));
        if actual != expected {''')
    (work/'constant_compatibility.rs').write_text(test)
    adapter=lower/'styles/oracle/adapter'
    def project(name):
        return re.sub(r'crate::tags::record\("[a-z_]+"\);','',(adapter/name).read_text())
    (work/'lower_fold_graph.rs').write_text(project('fold_graph.rs'))
    body=project('fold.rs').split('pub(crate) fn constant_template')[0]
    body=body.replace('#[cfg(test)]\nuse exact_plan::strings::MAX_STRING;', 'enum Limit { Visits, Depth, Bytes }')
    body=body.replace('let mut words =',r'print!("{}\t",crate::hex(&graph.data)); let mut words =')
    (work/'adapter.rs').write_text(body)
    driver('constants','-L',work,'-l','static=fold')
    output=run('./constants')
    rows=output.splitlines()
    assert rows[-1]=='constant oracle: 1963 cases, 0 mismatches',rows[-1]
    result='\n'.join(rows[:-1])+'\n'
    (work/'constants.tsv').write_text(result)
    assert vectors.read_text()==result,'support vector drift'

def replay(work,laser,run,source):
    rows=[]
    for line in vectors.read_text().splitlines():
        graph,expression,value=line.split('\t')
        graph=bytes.fromhex(graph)
        assert expression and (value=='-' or value.startswith('+'))
        answer=bytes.fromhex(value[1:])
        n=0xffffffff if value=='-' else len(answer)
        rows.append(struct.pack('<II',len(graph),n)+graph+answer)
    assert len(rows)==1963
    source+='\n'+(here/'constants.lsrk').read_text()
    names=[]
    for i in range(0,len(rows),64):
        batch=rows[i:i+64]
        data=''.join(f'\\x{x:02x}' for x in b''.join(batch))
        name='test_cl_entry_constants_'+str(i)
        names.append(name)
        capacity=262144 if i+64>=len(rows) else 1024
        source+=f'''
pub fn {name}() -> bool:
  facets fuel
  var dst: FixedArray[u8,{capacity}]=fixed_new()
  return cl_entry_constants(data: b"{data}", count: {len(batch)}, edit dst: dst.as_mut_slice())
'''
    (work/'constants.lsrk').write_text(source)
    print(parity_report(run(laser,'test','constants.lsrk','--json'),'constants.lsrk',names),flush=True)
    (work/'constants.lsrk').write_text(source.replace('pub fn test_cl_', '@export_abi\npub fn test_cl_'))
    flags=[a for name in names for a in ('--wasm-export','laser_'+name)]
    run(laser,'build','constants.lsrk','--release','--lean','--target=wasm32','--wasm-ld-arg=-zstack-size=524288',*flags)
    run('node',here/'constants.js',*names)
    return dict(expressions=len(rows),tests=len(names),wasm=len(names),
                vectors_sha256=hashlib.sha256(vectors.read_bytes()).hexdigest(),
                source_sha256=hashlib.sha256(source.encode()).hexdigest())
