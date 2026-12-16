# Use Cargo's exact artifacts, including host build dependencies. Nothing
# under the Rust checkout is replaced, relinked in place or generated.
src=rust/'engine/core-products'
original,executable,build_libs,libs=product_graph(run,work,rust,3)
run(3,executable,cwd=src)
out=work/'products'
if out.exists(): shutil.rmtree(out)
out.mkdir()
env['OUT_DIR']=str(out)
compile_rs(root/'oracle/adapter/build.rs',build_libs,['exact_schema','exact_core_link','exact_plan','contract'],'products_build',3,['-Copt-level=0'])
run(3,work/'products_build',cwd=src)
files=[p for p in original.iterdir() if p.suffix in ('.rs','.plan')]
assert files
for p in files: assert (out/p.name).read_bytes()==p.read_bytes(),p.name
ev['artifacts']=len(files)
compile_rs(src/'tests/selection.rs',libs,[k for k in libs if k.startswith('exact_')],'selection_k',3,['--test','-Copt-level=0'])
ev['selection']=run(3,work/'selection_k',cwd=src).strip().splitlines()[-1]

# Keep the original link constants as the type arguments required by
# CoreEngine. Check them at runtime and exercise K's frame protocol.
examples=['adapter_hello','adapter_opacity','adapter_colour','adapter_list',None,None,
          'adapter_route','adapter_block_option','adapter_bound_scroll','adapter_named',
          'seed_adapter_hello_data','seed_adapter_hello_list','seed_adapter_hello_styles','bare_hello']
def example_suite(through_k):
    folder=work/('examples_k' if through_k else 'examples_reference')
    folder.mkdir(exist_ok=True)
    driver=['include!(env!("BINDINGS"));'] if through_k else []
    calls=[]
    if through_k: shutil.copy(root/'oracle/adapter/product.rs',folder)
    for i,name in enumerate(examples):
        if not name: continue
        body=(src/'examples'/(name+'.rs')).read_text().replace('fn main()', 'pub fn main()')
        body=body.replace('mod product;','use crate::product;')
        if through_k:
            body=body.replace('>(\n        include_bytes!',f'>(\n        {i}, include_bytes!')
            if name=='bare_hello':
                body=body.replace('320 * 64, 640 * 64','crate::ffi::cp_viewport(true,0).unwrap() as _, crate::ffi::cp_viewport(true,1).unwrap() as _')
                body=body.replace('let revision =','assert_eq!(crate::ffi::cp_step(1, LINKS.selection(), true, true, false).unwrap(),3);\n    let revision =')
                body=body.replace('session.acknowledge(epoch).unwrap();','session.acknowledge(epoch).unwrap();\n    assert_eq!(crate::ffi::cp_step(4, LINKS.selection(), true, true, false).unwrap(),13);')
        (folder/(name+'.rs')).write_text(body)
        driver.append('mod '+name+';')
        calls.append(name+'::main();')
    driver.append('mod product;')
    if not through_k: shutil.copy(src/'examples/product/mod.rs',folder/'product.rs')
    driver.append('fn main(){'+'\n'.join(calls)+'}')
    (folder/'main.rs').write_text('\n'.join(driver))
    compile_rs(folder/'main.rs',libs,[k for k in libs if k.startswith('exact_')],folder/'suite',3,['-Copt-level=0'])
    run(3,folder/'suite')
    return len(calls)
ev['example_runs']=[example_suite(False),example_suite(True)]
