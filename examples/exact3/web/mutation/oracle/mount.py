import gzip,json,os,shutil
from pathlib import Path

vectors=Path('oracle/mount.json.gz')
def harvest(work,item,run,refresh=False):
    root=Path(os.environ['RUST_TREE'])/'web/src'
    src=(root/'mutation_template_tests.rs').read_text()
    a=src.index('    let anchor = "/*resource.mount*/"')
    b=src.index('\n}',a)
    loop=src[a:b].replace('            assert!(', '            vector(&seed,&plan);\n            assert!(')
    (work/'mount-seeds.rs').write_text('{\n'+loop+'\n}\n')
    (work/'mount-reference.rs').write_text(item('events','replace_once')+item('sources','request_mount'))
    for name in ['mutation.js','resource.js']:shutil.copy(root/name,work)
    shutil.copy('oracle/mount.rs',work)
    run('rustc','--edition=2021','-O',work/'mount.rs','-o',work/'mount')
    data=[]
    for row in run(work/'mount').splitlines():
        n,flags,source,tag,answer=row.split('\t')
        data.append([int(n),json.loads(flags),bytes.fromhex(source).decode(),tag,bytes.fromhex(answer).decode()])
    if refresh:vectors.write_bytes(gzip.compress(json.dumps(data).encode(),mtime=0))
    assert data==json.loads(gzip.decompress(vectors.read_bytes()))
    return dict(test='seeded_mount_admission_requires_one_template_point',seeds=sum(row[3]=='Err' for row in data),rows=len(data))

def generated(work,run):
    os.environ['BINDINGS']=str(work/'webmutation.rs')
    run('rustc','--edition=2021','-O','--cfg','linked',work/'mount.rs','-L',work,'-lstatic=webmutation','-o',work/'linked-mount')
    count=int(run(work/'linked-mount','generate'))
    assert count==1000000
    return count

def tests(lit):
    result=[]
    for i,(n,flags,source,tag,answer) in enumerate(json.loads(gzip.decompress(vectors.read_bytes()))):
        items=[f'pub fn test_web_mutation_mount_{i}() -> bool:', 'facets fuel',
               f'var buf: FixedArray[u8, {max(len(source.encode()),len(answer.encode()))+64}]=fixed_new()',
               f'let status=web_mutation_mount(source: {lit(source)}, mutations: {n}, resources: {lit(bytes(flags).decode())}, edit dst: buf.as_mut_slice())']
        if tag=='Err':
            items+=['if status!= -37: return false','let size=web_mutation_error(code: status, edit dst: buf.as_mut_slice())']
        else:items.append('let size=status')
        items.append(f'return size=={len(answer.encode())} and buf.as_slice().eq_at(0,{lit(answer)})')
        result.append('\n\t'.join(items)+'\n')
    return '\n'.join(result)
