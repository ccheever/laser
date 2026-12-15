from check import *
def wasm(suite,names):
    body=suite.replace('pub fn test_cl_controls_', '@export_abi\npub fn test_cl_controls_')
    (work/'portable.lsrk').write_text(body)
    run('wasm',laser,'build','portable.lsrk','--target=wasm32','--release','--lean',
        *[a for name in names for a in ('--wasm-export','laser_'+name)])
    print(run('wasm_run','node',here/'wasm.js',str(len(names))))
if __name__=='__main__':
    from harvest import packets
    suite=program()+replay((here/'picker.tsv').read_text())+packets((here/'vectors.tsv').read_text())
    wasm(suite,re.findall(r'^pub fn (test_cl_controls_\w+)\(',suite,re.M))
