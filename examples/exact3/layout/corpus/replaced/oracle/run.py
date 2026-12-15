from source import *
imports=join(['generator/arena.lsrk'])+'\n'

def extra():
    result=native_cases('replaced',plan,trees,custom)
    result['sweep_mutations']=reject_sweeps('replaced',plan)
    return result

def suite(data):
    return tree_tests('replaced',plan,trees,data)

faults={
    'natural leaf':('x=1137','x=1136'),
    'nested minimum':('if p[3]!=0:', 'if p[3]==0:'),
    'cyclic padding':('pad=23','pad=22'),
    'signed margin':('key: 12, t: 1, a: -3','key: 12, t: 1, a: 3'),
    'unconstrained SVG':('limit=163','limit=162'),
    'ratio limit':('t: 2, a: 4097','t: 2, a: 4096'),
    'trailing span':('s: b" yy"','s: b"yy"'),
    'twice natural':('p[axis]*((p[3]+1)/2)','p[axis]*((p[3]+2)/2)'),
    'ratio axis':('key: 5+p[5]/2','key: 6-p[5]/2'),
    'minimum content':('dst[n+1]=1','dst[n+1]=2'),
}
verify('replaced',modules,suite,faults,extra,imports,support)
