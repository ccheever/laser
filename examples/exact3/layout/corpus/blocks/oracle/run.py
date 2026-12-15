from source import *
imports=join(['vendor/base/fields.lsrk','vendor/base/number.lsrk','shared.lsrk','shared/cases.lsrk','generator/arena.lsrk'])+'\n'

def extra():
    bridge=Path('generator/oracle/adapter.rs').read_text().split('pub fn generate(')[0]
    body='mod lc_generator {'+bridge.replace('lc_gen as k,','').replace('fn read(row:', 'pub(crate) fn read(row:')+'}\n'
    result=compare('blocks',plan,custom,body)
    main='mod lc {include!(concat!(env!("LC_LIB"),"/blocks.rs"));}\n'+read('offsets')
    exe=compile_oracle('blocks_names',main,{
        'controls/mod.rs':'pub fn calc(n:&str)->i32{calculated_width::special_offset(n).raw()}',
        'controls/calculated_width.rs':lambda s:s.replace('fn special_offset(', 'pub(super) fn special_offset(')
    },['blocks'])
    result['offsets']=json.loads(run(exe))
    return result

def suite(data):
    rows=[]
    viewport=[]
    tests=[Path('blocks/oracle/replay.lsrk').read_text()]
    for i,(key,*args) in enumerate(data):
        if key=='viewport_case':
            index,name,tree=args
            assert len(viewport)==index
            viewport.append([len(name.encode()),*name.encode(),len(tree),*tree])
            continue
        if key=='tree':
            kind,n,v=args
            call=f'lc_blocks_check_tree(kind: {kind}, index: {n}, expected: {words(v)})'
        elif key=='mode':
            seed,n,index,lr=args
            call=f'lc_blocks_vertical(seed: {seed}, count: {n})=={2*index+int(lr)}'
        elif key=='calc':
            name,value=args
            expected='as_i32(2147483648)' if value==-2147483648 else str(value)
            call=f'lc_blocks_displacement({raw(name)})== {expected}'
        else:
            rows.append([key,*args])
            continue
        tests.append(f'pub fn test_lc_blocks_extra_{i}() -> bool:\n\tfacets fuel\n\treturn {call}\n')
    assert len(viewport)==24
    batch=words([len(viewport),*(v for case in viewport for v in case)])
    tests.append(f"pub fn test_lc_blocks_viewport_cases() -> bool:\n\tfacets fuel\n\treturn lcb_viewport_expect(expected: {batch})\n")
    tests.append(matrix_tests('blocks',plan,rows))
    return '\n'.join(tests)

faults=matrix_faults('blocks',plan)
faults.update({
    'viewport family':('b"viewport-containing-direction"','b"viewport-containing-Direction"'),
    'viewport name':('b"px inset None"','b"px inset none"'),
    'viewport missing':('while lc_blocks_viewport(index: rows.len','while rows.len!=0 and lc_blocks_viewport(index: rows.len'),
    'viewport replaced':('dst[pos+j]=as_i32(names.at(c.name_first+j))','dst[pos+j]=0'),
    'viewport root':('root: used, nodes: next','root: 0, nodes: next'),
    'box index':('seed*%2654435761','seed*%2654435762'),
    'signed zero':('b"negative-zero-divisor"','b"positive-zero-divisor"'),
    'minimum floor':('height=31*64+1','height=31*64+2'),
    'end margin':('key: 13, t: 1, a: params[2]','key: 13, t: 1, a: params[1]'),
    'inset':('key: 24, t: 1, a: 17','key: 24, t: 1, a: 18')
})
verify('blocks',modules,suite,faults,extra,imports,support)
