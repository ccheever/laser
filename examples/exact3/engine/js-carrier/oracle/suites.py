from pathlib import Path
from clock import tests
from join import source
from harvest import render

names=['deadline','carrier','messages','frame','account']

def checks(name):
    if name=='deadline':
        return tests()
    body=Path('oracle',name+'.lsrk').read_text()+'\n'
    if name=='messages':
        return body+render()
    vectors=Path('oracle/vectors.lsrk').read_text()
    for test in vectors.split('@export_abi\n')[1:]:
        kind='account' if test.startswith('pub fn test_jc_identity_') else 'frame' if test.startswith('pub fn test_jc_wire_') else 'carrier'
        if kind==name:body+='@export_abi\n'+test
    return body
