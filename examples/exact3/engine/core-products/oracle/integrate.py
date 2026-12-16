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
directives=run(3,work/'products_build',cwd=src)
assert directives==(original.parent/'run/stdout').read_text()
ev['directives']=len(directives.splitlines())
files=[p for p in original.iterdir() if p.suffix in ('.rs','.plan')]
assert files and {p.name for p in files}=={p.name for p in out.iterdir() if p.is_file()}
for p in files: assert (out/p.name).read_bytes()==p.read_bytes(),p.name
ev['artifacts']=len(files)
# Each challenged result must change the observed file set, bytes, or
# process status. Give every run fresh storage and preserve the oracle.
def artifacts(directory):
    return {f.name:f.read_bytes() for f in directory.iterdir() if f.is_file()}
for entry in ('cp_job','cp_bindings','cp_find','cp_fixture'):
    temp=work/'challenge-products'
    if temp.exists():shutil.rmtree(temp)
    temp.mkdir()
    challenge(entry,[work/'products_build'],(0,directives.encode(),artifacts(original)),src,
              lambda p:(p.returncode,p.stdout,artifacts(temp)),dict(OUT_DIR=str(temp)))

compile_rs(src/'tests/selection.rs',libs,[k for k in libs if k.startswith('exact_')],'selection_k',3,['--test','-Copt-level=0'])
ev['selection']=run(3,work/'selection_k',cwd=src).strip().splitlines()[-1]

# Keep the original link constants as the type arguments required by
# CoreEngine. Check them at runtime and exercise K's frame protocol.
examples=['adapter_hello','adapter_opacity','adapter_colour','adapter_list',None,None,
          'adapter_route','adapter_block_option','adapter_bound_scroll','adapter_named',
          'seed_adapter_hello_data','seed_adapter_hello_list','seed_adapter_hello_styles','bare_hello']
exec((here/'configure.py').read_text(),globals())
choices=configure(examples)
def example_suite(through_k):
    folder=work/('examples_k' if through_k else 'examples_reference')
    folder.mkdir(exist_ok=True)
    driver=['include!(env!("BINDINGS"));'] if through_k else []
    calls=[]
    if through_k:
        # Check the inputs observed at the host boundary even on an engine
        # which tolerates a changed path or viewport.
        calls.append('assert_eq!(ffi::cp_viewport(false,0).unwrap(),320);')
        calls.append('let mut path=[0;1]; assert_eq!(ffi::cp_input(0,3,&mut path).unwrap(),1); assert_eq!(&path,b"/");')
    if through_k: shutil.copy(root/'oracle/adapter/product.rs',folder)
    for i,name in enumerate(examples):
        if not name: continue
        body=(src/'examples'/(name+'.rs')).read_text().replace('fn main()', 'pub fn main()')
        body=body.replace('mod product;','use crate::product;')
        if through_k:
            body=specialize(body,i,choices)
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
    return sum(1 for c in calls if c.endswith('::main();'))
ev['example_runs']=[example_suite(False),example_suite(True)]

for entry in ('cp_product','cp_step','cp_input','cp_viewport','cp_resume'):
    challenge(entry,[work/'examples_k/suite'])
