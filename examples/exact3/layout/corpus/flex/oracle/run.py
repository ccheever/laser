from source import *
imports=join(['generator/arena.lsrk'])+'\n'

def extra():
    result=native_cases('flex',plan,trees,custom)
    result['sweep_mutations']=reject_sweeps('flex',plan)
    from draws import compare_draws
    result['draws']=compare_draws()
    return result

def suite(data):
    tests=[tree_tests('flex',plan,trees,[r for r in data if r[0] not in ('para','flexdraw')]),
           Path('flex/oracle/replay.lsrk').read_text()]
    for i,(tag,*values) in enumerate(data):
        if tag=='para':
            s,w,m,r,status,v=values
            call=f'lcf_check_para(s: {raw(s)}, width: {w}, mode: {m}, rtl: {str(r).lower()}, status: {status}, expected: {words(v)})'
        elif tag=='flexdraw':
            h,items,v=values
            call=f'lcf_check_draw(header: {words(h)}, rows: {words(items)}, expected: {words(v)})'
        else: continue
        tests.append(f'pub fn test_lc_{tag}_{i}() -> bool:\n\tfacets fuel\n\treturn {call}\n')
    return '\n'.join(tests)

faults={
    'soft hyphen':('w[start+1]=173','w[start+1]=174'),
    'unclosed group':('return -3\n\tif mode','return -2\n\tif mode'),
    'edge clamp':('if value<0: value=0','if value<0: value=1'),
    'factor':('k: -2, t: 1, a: v[1]','k: -2, t: 1, a: v[2]'),
    'projection':('key: 25, t: 1, a: -16','key: 25, t: 1, a: -15'),
    'scroll extent':('p[0]+73','p[0]+72'),
    'word wrap':('p[0]*320-p[2]','p[0]*320+p[2]'),
}
verify('flex',modules,suite,faults,extra,imports,support)
