# Use Cargo's exact artifacts, including host build dependencies. Nothing
# under the Rust checkout is replaced, relinked in place or generated.
src=rust/'engine/core-products'
args=['test','--offline','--locked','-p','exact-core-products','--test','selection']
artifacts=run(3,'cargo',*args,'--no-run','--message-format=json',cwd=rust)
libs={}
dep=work/'deps'
dep.mkdir(exist_ok=True)
for a in map(json.loads,artifacts.splitlines()):
    if a.get('reason')=='build-script-executed' and 'core-products' in a['package_id']:
        original=P(a['out_dir'])
    if a.get('executable') and a['target']['name']=='selection':
        executable=a['executable']
    for f in a.get('filenames',[]):
        if f.endswith(('.rlib','.so','.dylib')):
            if f.endswith('.rlib'): libs[a['target']['name']]=f
            link=dep/P(f).name
            if not link.exists(): link.symlink_to(f)
run(3,executable,cwd=src)
out=work/'products'
if out.exists(): shutil.rmtree(out)
out.mkdir()
env['OUT_DIR']=str(out)
compile_rs(root/'oracle/adapter/build.rs',libs,['exact_schema','exact_core_link','exact_plan','contract'],'products_build',3)
run(3,work/'products_build',cwd=src)
files=[p for p in original.iterdir() if p.suffix in ('.rs','.plan')]
assert files
for p in files: assert (out/p.name).read_bytes()==p.read_bytes(),p.name
ev['artifacts']=len(files)
compile_rs(src/'tests/selection.rs',libs,[k for k in libs if k.startswith('exact_')],'selection_k',3,['--test'])
ev['selection']=run(3,work/'selection_k',cwd=src).strip().splitlines()[-1]
