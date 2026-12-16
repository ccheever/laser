"""Generate per-observation K assertions against the committed oracle bytes."""
from build import *

def octets(data):
    return 'b"'+''.join('\\x%02x'%b for b in data)+'"'

def array(name,values):
    return [f'var {name}: FixedArray[u32, {len(values)}]=fixed_new()']+[
        f'{name}[{i}]={value}' for i,value in enumerate(values) if value]

def test(name,lines):
    return '@export_abi\npub fn test_apple_'+name+'() -> bool:\n\tfacets fuel\n\t'+'\n\t'.join(lines)+'\n'

def styled(case):
    kind,bits,space=case['offer']
    width,runs,para,data,metrics=case['answer']
    lines=['var spans: Arena[AppleSpan]=arena_new(0)','var data: Arena[u8]=arena_new(0)',
        'var words: Arena[u32]=arena_new(0)',
        f'var r=AppleMeasure(callback: 1, runs: 0, count: 0, width_kind: {kind}, width: {bits}, height_kind: 2, height: 0, paragraph: 0)',
        f'if apple_text_offer(kind: r.width_kind, bits: r.width, whitespace: {space})!={width}: return false']
    for i,(text,row) in enumerate(case['runs']+[[[],case['strut']]]):
        lines+=array('s'+str(i),row)
        final=str(i==len(case['runs'])).lower()
        lines.append(f'if not apple_measure(edit request: r, edit spans:, edit data:, edit words:, text: {octets(text)}, row: s{i}.as_slice(), strut: {final}): return false')
    lines += [f'if r.count!={len(case["runs"])} or r.paragraph!={len(runs)} or words.len!={len(runs+para)} or data.len!={len(data)}: return false',
        f'var dst: FixedArray[u32, {len(runs+para)}]=fixed_new()',
        f'var slab: FixedArray[u8, {len(data)}]=fixed_new()',
        'var m: FixedArray[u32, 3]=fixed_new()',
        'if not apple_text_publish(request: r, words:, data:, edit rows: dst.as_mut_slice(), edit bytes: slab.as_mut_slice(), edit metrics: m.as_mut_slice()): return false',
        f'if not slab.as_slice().eq_at(0,{octets(data)}): return false']
    lines+=array('expected',runs+para)
    lines+=['for j in 0..<dst.len:', '\tif dst[j]!=expected[j]: return false']
    lines+=['return '+' and '.join(f'm[{i}]=={x}' for i,x in enumerate(metrics))]
    return lines

def tests():
    rows=[json.loads(l) for l in (root/'oracle/styled.jsonl').read_text().splitlines()]
    return ''.join(test(f'styled_{i}',styled(row)) for i,row in enumerate(rows))

def check(name,source):
    path=name+'.lsrk'
    (work/path).write_text(source)
    result=json.loads(run([laser,'test',path,'--native-timeout-ms','3600000','--json']))
    assert result['ok'] and result['passed']>0 and not result['fuel_exhausted']
    assert set(result['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    assert [(e['path'],e['status']) for e in result['entries']]==[(path,'complete')]
    run([laser,'build',path,'--target=wasm32','--release','--lean','-o',name+'.wasm'])
    wasm=int(run(['node',root.parent/'oracle/wasm.js',name+'.wasm']))
    assert wasm==result['passed']
    return dict(arms=result['arms'],passed=result['passed'],wasm=wasm)

if __name__=='__main__':
    stage()
    print(check('full',providers()+library('styled')+tests()))

def cache():
    out=[]
    for idx,part in enumerate((root/'oracle/cache.txt').read_text().split("START ")[1:]):
        label,*samples=part.splitlines()
        lines=['var rows: Arena[AppleLabel]=arena_new(0)','var data: Arena[u8]=arena_new(0)',
               'var answers: Arena[AppleMetrics]=arena_new(0)','var keys: Arena[u32]=arena_new(0)',
               'var dst: FixedArray[u32, 3]=fixed_new()','var count: f32=0.0',
               'let text='+octets(json.loads(label))]
        for i,line in enumerate(samples):
            key,answer=json.loads(line)
            lines+=array('k'+str(i),key)
            args=f'text:, key: k{i}.as_slice(), offer: 2, width: 0'
            lines+=[
                'let eligible'+str(i)+'=apple_text_label(bytes: as_u64(text.len), flags: 127)',
                f'if not eligible{i} or not apple_text_hit(rows:, data:, answers:, keys:, {args}, edit dst: dst.as_mut_slice()):',
                '\tcount=count+1.0','\tdst[0]=f32_to_bits(count)','\tdst[1]=1094713344','\tdst[2]=1091567616',
                f'\tif eligible{i}:',
                '\t\tlet m=AppleMetrics(width: dst[0], height: dst[1], baseline: dst[2])',
                f'\t\tif not apple_text_commit(edit rows:, edit data:, edit answers:, edit keys:, {args}, answer: m): return false',
                'if '+' or '.join(f'dst[{j}]!={x}' for j,x in enumerate(answer))+': return false']
        out.append(test(f'cache_{idx}',lines+['return true']))
    return ''.join(out)

def portable():
    return providers()+library('styled')+library('cache')

def cases():
    return tests()+cache()+(root/'oracle/private.lsrk').read_text()+(root/'oracle/styled_limits.lsrk').read_text()+(root/'oracle/cache_limits.lsrk').read_text()
