# Use the data lane's unchanged K implementation and its exact wire adapter.
# Keep the compiler artifacts outside this checkout.
folder=root/'vendor/apps/caltrain/data'
units=['wire','math','schedule','widget','value','map','lib']
code=Path('vendor/base/text.lsrk').read_text()+'\n'+'\n'.join(
    (folder/(u+'.lsrk')).read_text() for u in units)
(work/'integrated.lsrk').write_text(code+'\n'+Path('source.lsrk').read_text()+Path('lib.lsrk').read_text())
log=run(laser,'build','integrated.lsrk','--lean','--release','--emit-abi','.')
data['integrated_lean']=re.search(r'(\d+/\d+) CheckIr sites approved',log)[1]
run('clang','-O3','-ffp-contract=off','-c','integrated.c','-o','app.o',quiet=True)
env['APP_BINDINGS']=str(work/'integrated.rs')
env['K_ABI']=env['APP_BINDINGS']
original_deps=deps
deps='exact_data_seam'
rust('libcaltrain_data.rlib',folder/'adapter/lib.rs',
     ['--crate-name','caltrain_data','--crate-type=rlib','-Cmetadata=k_data'])
libs['caltrain_data']=str(work/'libcaltrain_data.rlib')
deps=original_deps
(work/'deps/libcaltrain_data.rlib').symlink_to(work/'libcaltrain_data.rlib')
