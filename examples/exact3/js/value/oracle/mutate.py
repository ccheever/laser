import json
import os
import subprocess
from vectors import d
from replay import emit, pack, records

# Every mutation must compile and fail a behavioral test.
edits = [
    ('index', 'token.len>1', 'token.len>2', 1, b'01'),
    ('unicode', 'x=65536+(x-55296)', 'x=65537+(x-55296)', 2, b'ud83d'),
    ('syntax', 'return 17', 'return 18', 2, b'[1,]'),
    ('duplicates', 'x<y)', 'x>y)', 2, b'"z":3'),
    ('decimal', 'if scale<0: return f64_to_bits(x/p)', 'if scale<0: return f64_to_bits(x*p)', 2, b'0.1'),
    ('formatter', 'buf[0]=48', 'buf[0]=49', 2, b'-0'),
    ('decode', 'return jv_put(edit buf:, x: v.count)', 'return jv_put(edit buf:, x: 0)', 4, b'[1,-0]'),
    ('reply', 'key: b"value"', 'key: b"other"', 5, b'"value":2'),
    ('encode', 'v.count=jv_word(s:, at:)', 'v.count=jv_word(s:, at:)-1', 6, b''),
    ('plan', 'count+=1\n\t\t\tstack.pop()', 'count+=2\n\t\t\tstack.pop()', 10, b''),
    ('pointer', 'if path[0]!=47', 'if path[0]!=48', 16, b'/1'),
    ('layout', 'h=jv_hash_word(hash: JV_FNV, x: n)', 'h=jv_hash_word(hash: JV_FNV, x: 0)', 13, b''),
    ('writer', 'flags=flags&6', 'flags=flags&7', 8, b'Hello'),
    ('view', 'view.dir+row*JV_DIR_ENTRY_BYTES', 'view.dir+row*JV_DIR_ENTRY_BYTES+1', 15, b'Hello'),
    ('mask', 'cell.null=true', 'cell.null=false', 9, b'Hello'),
    ('projection', 'v.count>row.maximum', 'v.count<row.maximum', 17, b'1.25'),
    ('graphql', 'b"the GraphQL operation failed"', 'b"unavailable"', 17, b'the GraphQL operation failed'),
    ('equality', 'if pair.ty==pair.id: continue', 'if pair.ty==pair.id: return false', 18, b''),
    ('clone', 'if not nodes.push(v)', 'if not nodes.push(jv_node(JV_NULL))', 11, b''),
    ('truncation', 'for i in 0..<40:', 'for i in 0..<39:', 17, b'cut'),
    ('depth', 'if top>64:', 'if top>63:', 10, b''),
    ('flat', 'requires a flat record shape', 'requires a record shape', 13, b'flat record shape'),
    ('width', 'if n>64: return jv_append', 'if n>65: return jv_append', 14, b'up to 64 fields'),
    ('directory', 'directory count differs', 'count differs', 8, b'directory count differs'),
    ('max_uint', 'v<=4294967295', 'v<=4294967294', 8, bytes.fromhex('0000e0ffffffef41')),
    ('schema', 'TypedSlab schema hash mismatch', 'schema mismatch', 9, b'schema hash mismatch'),
    ('ascii', 'ASCII flag contradicts', 'ASCII contradicts', 9, b'ASCII flag contradicts'),
    ('shape_error', 'a value outside its declared shape', 'wrong shape', 6, b'outside its declared shape'),
    ('slot', 'if op==1: action=3','if op==1: action=2',0,'slots'),
    ('memo', 'x: count-old','x: count',0,'memo'),
    ('identity', 'if jv_read(s: ids, at: j*8, width: 8)==key:', 'if j==1:',0,'handles'),
    ('cache', 'if size<64', 'if size<128', 7, 'trace'),
    ('M5', 'if bucket<8:', 'if bucket<7:', 7, 'bucket'),
]
src=(d/'value.lsrk').read_text()
small={}
for row in records():
    op,a,b,w=row
    if op not in (0, 7) and len(a)+len(b)+len(w)<4000:
        for label,_,_,x,needle in edits:
            if op!=x or label in small: continue
            if label=='depth' and w!=bytes([0,65,0,0,0]): continue
            if label=='layout' and w[0]!=0: continue
            if label=='max_uint' and a[9:10]!=bytes([3]): continue
            if x==op and (x!=10 or w[0]==0) and (x!=18 or w==bytes([1])) and needle in a+b+w and label not in small:
                small[label]=row
results=[]
for label,old,new,op,probe in edits:
    assert old in src and old!=new,label
    path=d/'mutant.lsrk'
    with path.open('w') as f:
        f.write(src.replace(old,new,1))
        if op==0:
            with open('oracle/abi.lsrk') as tests: f.write(tests.read())
        elif op==7:
            part, = (v for v in (d/'batches.lsrk').read_text().split('@export_abi')
                     if v.startswith('\nfn test_jv_cache_'+probe+'('))
            f.write('\n@export_abi'+part)
        else: emit(f,0,pack(small[label]))
    name='test_jv_cache_'+probe if op==7 else 'test_jv_batch_0'
    if op==0: name='test_jv_'+probe
    build=d/'mutation'
    build.mkdir(exist_ok=True)
    driver=build/'driver.c'
    driver.write_text('#include "mutant.h"\nint main(void) { bool ok=true; if(laser_'+name+'(&ok))return 2; return ok?0:1; }\n')
    subprocess.run([os.environ['LASER'],'build',str(path),'--target=native64','--release','--lean',
                    '--emit-abi',str(build),'--static-lib',str(build/'libmut.a')],check=True,stdout=subprocess.DEVNULL)
    subprocess.run(['clang','-O3','-ffp-contract=off',str(driver),str(build/'libmut.a'),'-o',str(build/'run')],check=True)
    status=subprocess.run([str(build/'run')]).returncode
    refused=status==1
    print(label,refused,status,flush=True)
    results.append(dict(label=label,refused=refused,status=status))
(d/'mutations.json').write_text(json.dumps(results))
assert all(x['refused'] for x in results)
