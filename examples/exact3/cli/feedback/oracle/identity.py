import shutil,json
from replay import lit

def stage(oracle,original,output):
    s=original.read_text()
    header=s[:s.index('pub fn sha256_hex')].replace('use sha2::{Digest, Sha256};','')
    header=header[:header.rindex('#[derive')].replace('use std::collections::BTreeMap;','')
    config=(oracle/'adapter/config.rs').read_text()
    output.write_text(header+(oracle/'adapter/identity.rs').read_text()+'\n'+config)

def compare(run,w,oracle,capture=False):
    original=run.tree/'cli/src/ops/feedback/identity.rs'
    shutil.copy(original,w)
    stage(oracle,original,w/'ad_identity.rs')
    shutil.copy(oracle/'identity_cases.rs',w)
    run.link(w/'identity_cases.rs','identity_cases','-L','.','-lstatic=manual',crates=['serde','contract_syntax','sha2','getrandom'])
    out=run.run(w/'identity_cases')
    if capture and not (oracle/'identity.jsonl').exists():(oracle/'identity.jsonl').write_text(out)
    assert out==(oracle/'identity.jsonl').read_text()
    return len(out.rstrip('\n').split('\n'))

def replay(oracle):
    tests='''
fn xf_digest(s,hash,hex: Slice[u8]) -> bool:
    var d: FixedArray[u8,260]=fixed_new()
    var tmp: FixedArray[u8,1]=fixed_new()
    let n=xcli_identity_bytes(op: 2,s:,key: b"",edit tmp: tmp.as_mut_slice(),edit d: d.as_mut_slice())
    if n!=64 or not d.as_slice().eq_at(0,hash): return false
    let m=xcli_identity_bytes(op: 0,s:,key: b"",edit tmp: tmp.as_mut_slice(),edit d: d.as_mut_slice())
    return m==as_i64(hex.len) and d.as_slice().eq_at(0,hex)
fn xf_env_test(s: Slice[u8],dir,disabled,ci,agent: u32) -> bool:
    if xcli_identity_env(op: 0,s:)!=dir: return false
    if xcli_identity_env(op: 1,s:)!=disabled: return false
    if xcli_identity_env(op: 2,s:)!=ci: return false
    return (ci|xcli_identity_env(op: 3,s:))==agent
fn xf_salt_test(n,want: u32) -> bool:
    var st: FixedArray[u32,2]=fixed_new()
    if xcli_salt(op: 0,ok: false,n: 0,edit state: st.as_mut_slice())!=1: return false
    return xcli_salt(op: 1,ok: true,n:,edit state: st.as_mut_slice())==want
'''.replace('    ','\t')
    tags=['ask','local','always','never']
    for i,row in enumerate(map(json.loads,(oracle/'identity.jsonl').read_text().rstrip('\n').split('\n'))):
        kind,*v=row
        if kind=='digest':
            n,h,b=v
            expr=f'xf_digest(s: {lit(bytes(range(n)))},hash: {lit(h)},hex: {lit(b)})'
        if kind=='env':
            s,d,g,c,a=v
            expr=f'xf_env_test(s: {lit(s)},dir: {int(d)},disabled: {int(g)},ci: {int(c)},agent: {int(a)})'
        if kind=='salt':
            n,same=v
            expr=f'xf_salt_test(n: {n},want: {7 if same else 2})'
        if kind=='policy':
            off,direct,wild,result=v
            tag=4 if result['include_surface'] else tags.index(result['mode'])
            expr=f'xcli_consent(disabled: {str(off).lower()},direct: {str(direct).lower()},wild: {tags.index(wild)})=={tag}'
        tests+=f'pub fn test_xcli_id_{i}() -> bool:\n\treturn {expr}\n'
    return tests

def mutations(run,batch,body,tests):
    seeds=[
        ('sha','return xf_hex(s: hash.as_slice(),','return xf_hex(s: hash.as_slice().take(16),','id_0'),
        ('hex','n: c&15','n: c&14','id_2'),
        ('disable','b"false") or xf_equal','b"true") or xf_equal','id_17'),
        ('ci','op==2 and not','op==7 and not','id_19'),
        ('agent','if op==3:\n\t\tif s.len','if op==30:\n\t\tif s.len','id_16'),
        ('wild','wild==1 or wild==3','wild==2 or wild==3','id_35'),
        ('direct','if direct: return 4','if direct: return 3','id_33'),
        ('salt','ok and n>=16','ok and n>16','id_49'),
    ]
    return batch.refuse(run,body,tests,['identity'],seeds,4,'feedback')
