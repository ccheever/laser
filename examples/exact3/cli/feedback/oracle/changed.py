import json,shutil
from replay import lit

def compare(run,w,oracle,capture=False):
    s=(run.tree/'cli/src/ops/feedback/session.rs').read_text()
    start=s.index('fn parse_git_status_porcelain_z')
    end=s.index('fn local_git_changed_file_count',start)
    loop=s.index('                for entry in out.stdout.split',end)
    stop=s.index('\n            }',loop)
    (w/'git_original.rs').write_text(s[start:end]+'''
fn rust_paths(status:&[u8],diff:&[u8])->BTreeSet<String>{
 let mut files=parse_git_status_porcelain_z(status);
'''+s[loop:stop].replace('out.stdout','diff')+'''
 files
}
''')
    src=(oracle/'adapter/changed.rs').read_text()
    (w/'git_adapted.rs').write_text(src[:src.index('fn local_git_changed_file_count')])
    shutil.copy(oracle/'changed_cases.rs',w)
    run.link(w/'changed_cases.rs','changed_cases','-L','.','-lstatic=manual',crates=['serde','contract_syntax','sha2','getrandom'])
    out=run.run(w/'changed_cases')
    if capture and not (oracle/'changed.jsonl').exists():(oracle/'changed.jsonl').write_text(out)
    assert out==(oracle/'changed.jsonl').read_text()
    return 10000+len(out.splitlines())

def replay(oracle):
    tests='''
fn xf_changed_check(status,diff,want: Slice[u8],n: i64) -> bool:
    facets fuel
    var slots: FixedArray[u32,64]=fixed_new()
    var text: FixedArray[u8,256]=fixed_new()
    if xcli_changed(status:,diff:,edit slots: slots.as_mut_slice(),edit text: text.as_mut_slice())!=n: return false
    var a: u32=0
    for j in 0..<want.len:
        if want[j]==0:
            var found=false
            for i in 0..<32:
                if slots[i*2+1]==j-a and text.as_slice().eq_at(slots[i*2],want.tail(a).take(j-a)): found=true
            if not found: return false
            a=j+1
    return a==want.len
'''.replace('    ','\t')
    for i,(s,d,paths) in enumerate(map(json.loads,(oracle/'changed.jsonl').read_text().splitlines())):
        want=b''.join(path.encode()+b'\0' for path in paths)
        tests+=f'pub fn test_xcli_changed_{i}() -> bool:\n\treturn xf_changed_check(status: {lit(bytes(s))},diff: {lit(bytes(d))},want: {lit(want)},n: {len(paths)})\n'
    tests+='pub fn test_xcli_changed_end() -> bool:\n\treturn xf_git_next(at: 4294967295,size: 4294967295)==4294967295 and xf_git_next(at: 1,size: 2)==2\n'
    return tests

def mutations(run,batch,body,tests):
    seeds=[
        ('short','if b-a<4','if b-a<=4','changed_1'),
        ('separator','s[a+2]!=32','s[a+2]==32','changed_2'),
        ('rename','s[a]==82','s[a]==85','changed_3'),
        ('copy','s[a+1]==67','s[a+1]==85','changed_4'),
        ('hidden','b".exact3/"','b".exact4/"','changed_5'),
        ('dedup','if slots[p+1]==n and','if slots[p+1]!=n and','changed_6'),
        ('edge','if at<size: return at+1','if at<=size: return at+1','changed_end'),
        ('lossy',r'b"\xef\xbf\xbd"',r'b"\xef\xbf\xbc"','changed_7'),
    ]
    return batch.refuse(run,body,tests,['changed'],seeds,4,'feedback')
