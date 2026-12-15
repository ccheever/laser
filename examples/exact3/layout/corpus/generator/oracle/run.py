from group import *

oracle=Path('generator/oracle')
support=Path('styles/oracle/pack.rs').read_text()+(oracle/'tree.rs').read_text()

def suite(data):
    src=(oracle/'replay.lsrk').read_text()
    for i,row in enumerate(data):
        if row[0]=='probe':
            _,v,result=row
            src+=f'\npub fn test_lc_probe_row_{i}() -> bool:\n\tfacets fuel\n\treturn lcg_check_probe(data: {words(v)}, result: {result})\n'
            continue
        if row[0]=='keys':
            _,f,reason,keys,ends,n=row
            src+=f'\npub fn test_lc_variety_{i}() -> bool:\n\tfacets fuel\n\treturn lcg_check_variety(f: {f}, reason: {raw(reason)}, keys: {raw(bytes(keys))}, ends: {words(ends)}, expected: {n})\n'
            continue
        seed,f,minimum,label,v,refusal=row
        src+=f'\npub fn test_lc_seed_{seed}() -> bool:\n\tfacets fuel\n\treturn lcg_check(seed: {seed}, f: {f}, minimum: {minimum}, label: {raw(label)}, expected: {words(v)}, refusal: {refusal})\n'
    return src

def extra():
    adapter=(oracle/'adapter.rs').read_text().replace('let mut w = vec![0; 1024];',
        'if std::env::args().len()>1 {return Node::default();} let mut w = vec![0; 1024];')
    assert 'args().len()' in adapter
    source=support+'\nuse k as lc_gen; mod adapter {'+adapter+'}\n'+(oracle/'native.rs').read_text()
    exe=compile_oracle('generator_native',source,libraries=['generator'])
    result=json.loads(run(exe))
    assert b'generation bypass' in run(exe,'skip',failure=True)
    result['bypass_refused']=True
    return result

faults={
 'distinct':('if result==2: total+=1','if result==1: total+=1'),
 'stream':('0x2bc18f6d349faec3','0x2bc18f6d349faec4'),
 'stage':('seed%500','seed%499'),
 'ordered insert':('w[p+1]<key','w[p+1]<=key'),
 'column paragraphs':('w[end]=120','w[end]=121'),
 'wrapping':('w[end]=88','w[end]=87'),
 'grid minimum':('kind: 1, tag: 3, a: min','kind: 1, tag: 3, a: min+1'),
 'family dispatch':('if f==13: root','if f==19: root'),
 'button':('w[id]=2\n','w[id]=1\n'),
 'refusal':('if clamp and legacy!=7','if clamp and legacy==7')
}
verify('generator',{},suite,faults,extra,support=support)
