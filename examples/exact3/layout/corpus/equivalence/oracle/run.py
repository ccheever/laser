from source import *
imports=join(['vendor/base/text.lsrk','generator/arena.lsrk'])+'\n'

def extra():
    result=native_cases('equivalence',plan,trees,custom)
    result['sweep_mutations']=reject_sweeps('equivalence',plan)
    from differential import compare_rules
    result['rules']=compare_rules()
    return result

def suite(data):
    tests=[tree_tests('equivalence',plan,trees,[r for r in data if r[0] not in ('box','meta','difference','flip')]),
           Path('equivalence/oracle/replay.lsrk').read_text()]
    for i,(tag,*v) in enumerate(data):
        if tag=='meta':
            assert all(len(row)<=limit for row,limit in zip(v,[96,256,64,128,96]))
            call='lceq_meta_test('+', '.join(k+': '+words(r) for k,r in zip('abcde',v))+')'
        elif tag=='box':
            t,x,y,m,r,out=v
            call=f'lceq_box_test(tag: {t}, bx: {x}, by: {y}, mode: {m}, input: {words(r)}, e: {words(out)})'
        elif tag=='difference':
            a,b,m,c,j,k=v
            call=f'lceq_diff_test(a: {words(a)}, b: {words(b)}, m: {words(m)}, code: {c}, i: {j}, j: {k})'
        elif tag=='flip':
            a,x,w,e=v
            call=f'lc_eq_flip(axis: {a}, x: {x}, width: {w})== {e}'
        else:continue
        tests.append(f'pub fn test_lc_equivalence_{tag}_{i}() -> bool:\n\tfacets fuel\n\treturn {call}\n')
    return '\n'.join(tests)

faults={
    'view box':('2+71*p[1]','2+70*p[1]'),
    'fit unit':('font*64-p[2]','font*64+p[2]'),
    'inner offer':('height: 80','height: 81'),
    'cyclic rule':('key: 9, t: 3, a: 50','key: 9, t: 3, a: 51'),
    'physical side':('return 34-k','return 33-k'),
    'edge delta':('moved>65535','moved>=65535'),
    'viewport exclusion':('exposed=position==0','exposed=position!=0'),
    'blank span':('if not base_whitespace','if base_whitespace'),
    'percentage':('or k==57: return t==3','or k==57: return t==2'),
    'mapped field':('return 2+as_i32(field)','return 3+as_i32(field)'),
    'axis':('axis-%x-%width','axis-%x+%width'),
}
verify('equivalence',modules,suite,faults,extra,imports,support)
