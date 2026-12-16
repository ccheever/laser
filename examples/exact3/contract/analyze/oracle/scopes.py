from pathlib import Path
import os,sys,tempfile,subprocess
deps='vendor/syntax/shared vendor/syntax/walk/binds vendor/syntax/walk/walk'.split()
def source(root,adapter=False):
    parts=[]
    for name in (deps[1:] if adapter else deps):
        p=root/(name+'.lsrk')
        owner=root.parent/p.relative_to(root/'vendor')
        if owner.exists(): assert p.read_bytes()==owner.read_bytes()
        parts.append(p.read_text().expandtabs(2).replace('@export_abi\n',''))
    return '\n'+'\n'.join(parts)+'\n'+(root/'scope.lsrk').read_text().expandtabs(2)

def wasm(run,root,d,laser):
    (d/'scope.lsrk').write_text(source(root))
    run(2,laser,'build','scope.lsrk','--release','--lean','--target=wasm32',
        '--wasm-export','laser_cp_scope','-o','scope.wasm',cwd=d,log='scope-build.log')
    run(2,'node',root/'oracle/scope.js',root/'oracle/scope.vec',cwd=d)

def check(run,root,d,laser):
    from native import native
    import json
    body=source(root)
    for i,line in enumerate((root/'oracle/scope.vec').read_text().splitlines()):
        rows,cells,ranges,edges,expected=json.loads(line)
        body+=f'\npub fn test_scopes_{i}() -> bool:\n'
        for name,ns in [('rows',rows),('cells',cells),('ranges',ranges),('edges',edges)]:
            kind='u64' if name=='cells' else 'u32'
            body+=f'  var {name}: FixedArray[{kind}, {max(1,len(ns))}]=fixed_new()\n'
            for j,n in enumerate(ns):body+=f'  {name}[{j}]={n}\n'
        body+=f'''  var dst: FixedArray[u32, {max(1,len(expected))}]=fixed_new()
  let n=cp_scope(rows: rows.as_slice(), cells: cells.as_slice(), ranges: ranges.as_slice(), edges: edges.as_slice(), edit dst: dst.as_mut_slice())
  if n!={len(expected)}: return false
'''
        for j,n in enumerate(expected):body+=f'  if dst[{j}]!={n}: return false\n'
        body+='  return true\n'
    (d/'scope_tests.lsrk').write_text(body)
    native(run,laser,d,'scope_tests.lsrk','scope-tests.log',30)

if __name__=='__main__':
    def invoke(_, *cmd,cwd,**opts):
        return subprocess.check_output(cmd,cwd=cwd,text=True)
    with tempfile.TemporaryDirectory() as work:
        (check if sys.argv[1:] else wasm)(invoke,Path.cwd(),Path(work),os.environ['LASER'])
