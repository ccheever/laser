from source import *
imports=join(['generator/arena.lsrk'])+'\n'

def extra():
    result=native_cases('position',plan,trees,custom)
    assert b'matrix mismatch' in run(OUT/'position_native','pattern',failure=True)
    result['bypass_refused'].append('pattern')
    result['sweep_mutations']=reject_sweeps('position',plan)
    mods={'controls/mod.rs':lambda s:s.replace('mod place_space;', 'pub mod place_space;'),
          'controls/place_space.rs':read('adapter').replace('fn drawn(', 'fn k_drawn(')+read('pattern_check')}
    bridge=Path('generator/oracle/adapter.rs').read_text().split('pub fn generate(')[0]
    main='mod lc {include!(concat!(env!("LC_LIB"),"/position.rs"));}\nmod lc_generator {'+bridge.replace(
        'lc_gen as k,','').replace('fn read(row:', 'pub(crate) fn read(row:')+'}\nfn main(){controls::place_space::check_pattern();}'
    exe=compile_oracle('position_patterns',main,mods,['position'])
    counts=json.loads(run(exe))
    assert sum(counts)==1_000_000 and min(counts)>0
    result['patterns_by_mode']=counts
    assert b'pattern mismatch' in run(exe,'skip',failure=True)
    result['bypass_refused'].append('drawn')
    return result

def suite(data):
    tests=[tree_tests('position',plan,trees,[r for r in data if r[0] not in ('pattern','expanded')]),
           Path('position/oracle/replay.lsrk').read_text()]
    expanded={}
    for tag,i,s in (r for r in data if r[0]=='expanded'):
        assert expanded.setdefault(i,s)==s
    assert len(expanded)==138
    for i,s in expanded.items():
        tests.append(f'pub fn test_lc_expanded_{i}() -> bool:\n\tfacets fuel\n\treturn lcp_expanded(index: {i}, expected: {raw(s)})\n')
    for i,(tag,*values) in enumerate(data):
        if tag!='pattern':continue
        s,m,v=values
        tests.append(f'pub fn test_lc_pattern_{i}() -> bool:\n\tfacets fuel\n\treturn lcp_check(s: {raw(s)}, mode: {m}, expected: {words(v)})\n')
    return '\n'.join(tests)

faults={
    'context selection':('tag=index-120','tag=index-121'),
    'direction mark':('w[start+2]=143','w[start+2]=142'),
    'collapsing':('mode<2 or mode==4','mode<2 or mode==3'),
    'atomic':('(p[3]-3)*4','(p[3]-3)*5'),
    'wrapper':('if p[4]==2:', 'if p[4]==1:'),
    'own direction':('if index%3==1:', 'if index%3==0:'),
    'inset':('key: 26, t: 1, a: 10','key: 26, t: 1, a: 11'),
    'clear':('key: 31, t: 3, a: 0','key: 31, t: 2, a: 0'),
}
verify('position',modules,suite,faults,extra,imports,support)
