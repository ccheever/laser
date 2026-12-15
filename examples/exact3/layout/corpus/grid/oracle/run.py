from source import *
imports=join(['generator/arena.lsrk'])+'\n'

def extra():
    result=native_cases('grid',plan,trees,custom)
    result['sweep_mutations']=reject_sweeps('grid',plan)
    return result

def suite(data):
    tests=[tree_tests('grid',plan,trees,[r for r in data if r[0]!='rect']),
           Path('grid/oracle/replay.lsrk').read_text()]
    rows=[r[1:] for r in data if r[0]=='rect']
    assert rows[:448]==rows[448:] and len(rows)==896
    for start in range(0,448,16):
        record=words([v for r in rows[start:start+16] for a in r for v in a])
        tests.append(f'pub fn test_lc_grid_rect_{start}() -> bool:\n\tfacets fuel\n\treturn lcgr_rectangles({record})\n')
    return '\n'.join(tests)

faults={
    'row breadth':('kind: 0, tag: 6, a: 1','kind: 0, tag: 6, a: 2'),
    'aspect':('key: 58, t: 0, a: 2, b: 1','key: 58, t: 0, a: 3, b: 1'),
    'span':('key: 67, t: 1, a: 1+p[1]','key: 67, t: 1, a: 2+p[1]'),
    'shorter span':('key: 15, t: 3, a: 10','key: 15, t: 3, a: 11'),
    'third track':('i%3==1','i%3==2'),
    'sparse':('i+2>=count','i+1>=count'),
    'odd area':('7360+%flags[2]','7360-%flags[2]'),
    'negative free space':('flags[5]!=0 and free<0','flags[5]!=0 and free>0'),
    'block centre':('height-%child[3]','height-%child[2]'),
}
verify('grid',modules,suite,faults,extra,imports,support)
