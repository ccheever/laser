from check import *
def wasm(suite,names):
    # Bound argv on macOS. Each export checks up to 64 tests in source order.
    exports=[]
    body=suite
    for start in range(0,len(names),64):
        name='test_cl_controls_batch_'+str(start)
        exports.append('laser_'+name)
        body+=f'\n@export_abi\npub fn {name}() -> bool:\n  facets no_gc, fuel\n'
        for test in names[start:start+64]:
            body+=f'  if not {test}(): return false\n'
        body+='  return true\n'
    (work/'portable.lsrk').write_text(body)
    run('wasm',laser,'build','portable.lsrk','--target=wasm32','--release','--lean',
        *[a for name in exports for a in ('--wasm-export',name)])
    print(run('wasm_run','node',here/'wasm.js',str(len(exports))))
    return len(exports)
if __name__=='__main__':
    from harvest import packets
    suite=adapter_program()+replay((here/'picker.tsv').read_text())+packets((here/'vectors.tsv').read_text())+(here/'limits.lsrk').read_text()+(here/'heading_limits.lsrk').read_text()+(here/'loan_tests.lsrk').read_text()
    wasm(suite,re.findall(r'^pub fn (test_cl_controls_\w+)\(',suite,re.M))
