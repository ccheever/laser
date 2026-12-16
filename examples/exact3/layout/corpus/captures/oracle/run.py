from group import *
from source import *

from vendor import check_base
if sys.argv[1:]!=['replay']: check_base()
imports=join(['shared.lsrk','frames/geometry.lsrk','frames/ranges.lsrk','frames/box_page.lsrk'])+'\n'+production('styles')+'\n'+production('generator')+'\n'

def suite(data):
    src=[(folder/'replay.lsrk').read_text()]
    for i,(tag,*row) in enumerate(data):
        if tag=='rows':
            dev,held,error=row
            call=f'lcc_check_rows(dev: {raw(dev)}, held: {raw(held)}, script: LCC_SCRIPT, error: {raw(error)})'
        elif tag=='script':
            src.insert(0,f'const LCC_SCRIPT: Slice[u8]={raw(row[0])}\n')
            continue
        elif tag=='path':
            c,t,value=row
            call=f'lcc_path(corpus: {c}, set_id: {t}, expected: {raw(value)})'
        elif tag=='rotation':
            value,ok,n=row
            call=f'lcc_rotation(value: {raw(value)}, ok: {str(ok).lower()}, expected: {n})'
        elif tag=='frame':
            browser,s,full,compared,error=row
            buf=b''
            ends=[]
            for f in ([s] if browser else s.split('\t')):
                buf+=f.encode()
                ends.append(len(buf))
            call=f'lcc_check(s: {raw(buf)}, offsets: {words(ends)}, browser: {str(browser).lower()}, full: {raw(full)}, compared: {raw(compared)}, error: {raw(error)})'
        elif tag=='pair':
            c,dev,held,identity=row
            call=f'lcc_pair(corpus: {c}, dev: {raw(dev)}, held: {raw(held)}, expected: {raw(identity)})'
        elif tag=='sample':
            c,set_id,r,v=row
            call=f'lcc_sample(corpus: {c}, set_id: {set_id}, rotation: {r}, expected: {words(v)})'
        elif tag=='valid':
            s,ok=row
            call=f'lc_captures_is_digest({raw(s)})=={str(ok).lower()}'
        else:
            if tag=='hex': a,b,c,k,out=row[0],'','',0,row[1]
            else:
                a,b,c,host,out=row
                k=1+host
            call=f'lcc_hash(a: {raw(a)}, b: {raw(b)}, c: {raw(c)}, kind: {k}, expected: {raw(out)})'
        src.append(f'pub fn test_lc_captures_{i}() -> bool:\n\tfacets fuel\n\treturn {call}\n')
    return '\n'.join(src)

def extra():
    adapter=read('adapter').replace('let n = k::lc_captures_parse_frames','if std::env::args().len()>1 {return Ok(Vec::new())} let n = k::lc_captures_parse_frames')
    assert 'args().len()' in adapter
    exe=compile_oracle('captures_native','mod adapter {'+support()+adapter+read('store')+read('adapter/rows')+'}\n'+read('native'),{'captures.rs':read('pairs')},libraries=['captures'])
    ans=json.loads(run(exe))
    assert b'parser bypass' in run(exe,'skip',failure=True)
    ans['parser_bypass_refused']=True
    return ans

faults={
    'directory':('b"data/"','b"files/"'),
    'seconds':('seconds/3600','seconds/3599'),
    'column header':('b"5", edit dst:, edit state: pos.as_mut_slice()', 'b"4", edit dst:, edit state: pos.as_mut_slice()'),
    'mixed':('return -5\n\toffsets[0]', 'return -4\n\toffsets[0]'),
    'length':('if field.len!=32','if field.len!=31'),
    'prefix':('let hash=sha256_digest(msg: bytes)','let hash=sha256_digest(msg: b"")'),
    'rotation':('rotation%LC_CAPTURES_ROTATIONS','rotation%31'),
    'separator':('work[first.len]=0','work[first.len]=1'),
    'inline':('if compared and (flags&8)!=0','if compared and (flags&4)!=0'),
    'sign':('if negative: dst[pos+n]=0-%as_i32(v)','if negative: dst[pos+n]=as_i32(v)'),
    'port':('n!=10 or dst[p+9]<0','n!=10 or dst[p+9]< -1'),
    'minimum':('if kind==2 and count<2','if kind==2 and count<1'),
    'order':('s[start]==116 and (flags&12)==0','s[start]==116 and (flags&4)==0'),
    'missing box':('if fields[0]==0: return -4','if fields[0]==0: return -3'),
    'unit':('if bad: return -8','if bad: return -7'),
    'rectangle':('if status<0: return status\n\t\tdst[1]=3','if status<0: return status\n\t\tdst[1]=1')
}
if sys.argv[1:]==['bench']:
    from measure import bench
    bench(imports+production('captures'))
    sys.exit()
if sys.argv[1:]==['harvest']:
    exe=compile_oracle('captures_vectors',support()+read('vectors'),modules)
    (OUT/'fresh.xz').write_bytes(lzma.compress(run(exe)))
    sys.exit()
verify('captures',modules,suite,faults,extra,imports=imports,support=support())
