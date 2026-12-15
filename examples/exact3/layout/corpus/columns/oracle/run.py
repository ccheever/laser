from source import *
imports=join(['generator/arena.lsrk'])+'\n' if trees else ''

def extra():
    result=native_cases('columns',plan,trees,custom)
    result['sweep_mutations']=reject_sweeps('columns',plan)
    return result

def suite(data):
    return tree_tests('columns',plan,trees,data)

faults={
    'subpixel content':('key: 6, t: 2, a: p[2]', 'key: 6, t: 1, a: p[2]'),
    'padding edge':('key: 18, t: 1, a: 7','key: 18, t: 1, a: 8'),
    'ideal width':('key: 46, t: 0, a: 337','key: 46, t: 0, a: 137'),
    'gap':('key: 44, t: 2, a: 79','key: 44, t: 2, a: 80'),
    'break after':('id: first, key: 52','id: first, key: 51'),
    'maximum':('key: 10, t: 1, a: 288','key: 10, t: 1, a: 287'),
    'avoid':('key: 53, t: p[3]+1','key: 53, t: p[3]+0'),
    'deep':('parent: deep, h: 26','parent: deep, h: 27'),
    'border':('key: 21, t: 0, a: p[2]','key: 21, t: 0, a: p[1]'),
    'baseline':('key: 39, t: 7, a: 0','key: 39, t: 6, a: 0'),
}

verify('columns',modules,suite,faults,extra,imports,support)
