from group import *

oracle=Path('generator/oracle')
support=Path('styles/oracle/pack.rs').read_text()+(oracle/'tree.rs').read_text()

populations=[]
def suite(data):
    src=(oracle/'replay.lsrk').read_text()
    for i,row in enumerate(data):
        if row[0]=='population':
            populations.append(row[1:])
            continue
        if row[0] in ('projection','prefix'):
            if row[0]=='projection':
                _,first,name,(doc,shape,tree)=row
                size,a,b,c=1,1,1,1
            else:
                _,first,(a,b,c)=row
                name=doc=shape=tree=''
                size=3
            src+=f'\npub fn test_lc_population_{i}() -> bool:\n\tfacets fuel\n\treturn lcg_check_population(first: {first}, size: {size}, name: {raw(name)}, doc: {raw(doc)}, shape: {raw(shape)}, tree: {raw(tree)}, a: {a}, b: {b}, c: {c}, expected: 0)\n'
            continue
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
    assert len(populations)==28 and len({(c,s) for c,s,_ in populations})==28
    expected=OUT/'population.json'
    expected.write_text(json.dumps(populations))
    wasm_sets=int(run('node',oracle/'population.mjs',OUT/'wasmcheck.wasm',expected))
    assert wasm_sets==len(populations)
    adapter=(oracle/'adapter.rs').read_text().replace('let mut w = vec![0; 1024];',
        'if std::env::args().len()>1 {return Node::default();} let mut w = vec![0; 1024];')
    assert 'args().len()' in adapter
    adapter=adapter.replace('let mut words = 8192;', '''if std::env::args().nth(1).as_deref()==Some("variety-skip") {return [0;3];}
    let mut words = 8192;''').replace('0 => return counts.map', '''0 if std::env::args().nth(1).as_deref()==Some("variety-replace") => return [1;3],
            0 => return counts.map''').replace('let mut name = [0; 64];','''if std::env::args().nth(1).as_deref()==Some("labels-skip"){return String::new();}
    let mut name = [0; 64];''')
    assert all(key in adapter for key in ('variety-skip','variety-replace','labels-skip'))
    source=support+'\nuse k as lc_gen; mod adapter {'+adapter+'}\n'+(oracle/'native.rs').read_text()
    exe=compile_oracle('generator_native',source,libraries=['generator'])
    result=json.loads(run(exe))
    assert result['variety']==3*wasm_sets
    result['population_sets']=len(populations)
    result['wasm_population_sets']=wasm_sets
    assert b'generation bypass' in run(exe,'skip',failure=True)
    result['bypass_refused']=True
    result['population_refused']=[]
    for mode in ('variety-skip','variety-replace','labels-skip'):
        message=b'label bypass' if mode=='labels-skip' else b'variety bypass'
        assert message in run(exe,mode,failure=True)
        result['population_refused'].append(mode)
    return result

faults={
 'first seed':('seed: first+as_u64(i)','seed: first+as_u64(i)+1'),
 'projection order':('mode: 2-mode','mode: mode-1'),
 'population count':('result[j]=counts[j]','result[j]=0'),
 'population omitted':('for i in 0..<size:\n\t\tlet n=lc_generate_generate','for i in 0..<size:\n\t\tif i==0: return 0\n\t\tlet n=lc_generate_generate'),
 'exact pool':('key.len>pool.len-at','key.len>=pool.len-at'),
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
imports=join(['vendor/base/'+m+'.lsrk' for m in ('fields','cursor','number','text')]+
             ['shared.lsrk','frames/ranges.lsrk','shared/keys.lsrk'])+'\n'
imports+=production('styles')+'\n'+join(['ledger/shape.lsrk'])+'\n'
verify('generator',{},suite,faults,extra,imports,support,wasm_stack=131072)
