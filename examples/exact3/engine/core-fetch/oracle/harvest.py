from stage import root,work,Path,shutil,os,subprocess
import re,struct,json,hashlib
def harvest():
    tree=work/'rust-oracle'
    if not tree.exists():
        shutil.copytree(root,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    src=tree/'engine/core-fetch/src'
    pin=root/'engine/core-fetch/src'
    # Keep all Rust implementation bodies intact. In this caller-only copy
    # redirect fixture calls through observers. Integration uses clean tests.
    (src/'lib.rs').write_text((pin/'lib.rs').read_text()+'\n#[cfg(test)] mod harvest;\n#[cfg(test)] mod wire;\n#[test] fn z_boundaries(){ harvest::boundaries(); harvest::mapped_edges(); harvest::generated_plans() }\n')
    (src/'select.rs').write_text((pin/'select.rs').read_text()+"""
#[cfg(test)]
pub(crate) fn observe_rows(s:&[u8],sel:&Selection,path:&[String])->Option<Value>{
 let mut r=Reader::new(s,Spelled);
 let (v,_)=paged::walk(&mut r,sel,path,0,true,true).ok()?;
 r.end().ok()?;
 v
}
""")
    hostile=(pin.parent/'tests/hostile.rs').read_text()
    examples=hostile[hostile.index('const PLAN'):hostile.index('fn decode(')]+hostile[hostile.index('fn bodies()'):hostile.index('#[test]')]
    (src/'harvest.rs').write_text(Path('oracle/harvest.rs').read_text()+examples)
    shutil.copyfile('oracle/input.rs',src/'wire.rs')
    for f in ('select/bound/tests.rs','select/tests.rs','listed/tests.rs','select/paged_tests.rs'):
        text=(pin/f).read_text()
        if 'bound/' in f:
            text=text.replace('use crate::{decode, decode_bound, Counts};','use crate::Counts; use crate::harvest::{decode,decode_bound};')
            text=text.replace('crate::decode_bound_mapped(', 'crate::harvest::decode_bound_mapped(').replace('crate::page::<','crate::harvest::page::<')
        if 'listed/' in f:
            text=text.replace('listed(', 'crate::harvest::listed(')
        if 'paged_' in f:
            text=text.replace('decode_bound_paged(', 'crate::harvest::decode_bound_paged(')
        text=text.replace('select::<','crate::harvest::select::<')
        (src/f).write_text(text)
    path=work/'answers.bin'
    path.unlink(missing_ok=True)
    log=subprocess.check_output(['cargo','test','--offline','--locked','-p','exact-core-fetch','--lib','--','--test-threads=1'],cwd=tree,env=dict(os.environ,FETCH_VECTORS=str(path),FETCH_FAILURES=str(work/'failures.jsonl'),FETCH_REQUESTS=str(work/'requests.jsonl')),text=True)
    (work/'harvest.log').write_text(log)
    passed=int(re.search(r'test result: ok\. (\d+) passed',log)[1])
    assert passed and 'FAILED' not in log
    print('observer',passed,'passed')
    return passed
def cases():
    with (work/'answers.bin').open('rb') as f:
        def part(n):return f.read(int.from_bytes(n,'little'))
        while n:=f.read(4):
            case,meta=json.loads(part(n))
            s,w,b,e=[part(f.read(4)) for i in range(4)]
            yield case,meta,s,w,b,e
if __name__=='__main__':harvest()
