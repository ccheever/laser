import os,subprocess,shutil,sys
from pathlib import Path
work=Path(os.environ['TMPDIR'])
src=Path(os.environ['RUST_TREE'])
tree=work/'tree'
here=Path(__file__).resolve().parent
if not tree.exists():
    shutil.copytree(src,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
def install(name,body):
    dest=tree/'web/src'/name
    if dest.read_text()!=body:
        dest.write_text(body)
install('embed_build.rs',(here/'embed.rs').read_text())
s=(src/'web/src/lib.rs').read_text()
a=s.index('    if census.literal_regions')
b=s.index('        // The deferred draft',a)
s=s[:a]+"""    if publication::web_publication_fallback(census.literal_regions, result.is_err(),
        census.regions.is_some(), !census.refusals.is_empty()).unwrap()!=0 {
"""+s[b:]
a=s.index('        let pattern_shell =')
b=s.index('        census.ink_order =',a)
s=s[:a]+"""        let cover=publication::web_publication_cover(shells.contains(file), file=="404.html",
            census.shared_region_url, !plan.query_params.is_empty(),url.contains('?'),
            routed,request_regions,baked_stack).unwrap();
        let pattern_shell = shells.contains(file) || file == "404.html";
        census.defer_route_links=cover&1!=0;
        census.pattern_cover=cover&2!=0;
        census.defer_cover=cover&4!=0;
"""+s[b:]
install('lib.rs',s)
s=(src/'web/src/build_entry.rs').read_text()
a=s.index('    if outcome\n')
b=s.index('    let absent',a)
s=s[:a]+(here/'summary.rs').read_text()+s[b:]
install('build_entry.rs',s.replace('use std::collections::BTreeMap;', ''))
lib=work/'libpublication.rlib'
subprocess.run(['rustc','--edition=2021','--crate-type=rlib','--crate-name','publication',
                work/'publication.rs','-L',work,'-lstatic=publication','-O','-o',lib],check=True)
os.environ['NODE_OPTIONS']='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"'
os.environ.update(RUSTC_WORKSPACE_WRAPPER=str(here/'compiler.py'),PUBLICATION_LIB=str(lib),
                  CARGO_NET_OFFLINE='true',RUST_TEST_THREADS='2')
# A rebuilt archive must invalidate Cargo's scratch publisher even if the
# forwarding code stayed byte-identical.
(tree/'web/src/embed_build.rs').touch()
for package,flags in [('exact-static-web',['--lib','--test','caltrain-home','--test','multi_window_1212','--test','llp1184_web_p2']),('exact-web-routes-check',[])]:
    cmd=['cargo','test','--locked','--offline','-p',package,*flags,'--no-fail-fast']
    print(' '.join(cmd),flush=True)
    log=work/(package+'.log')
    with log.open('w') as stream:
        status=subprocess.run(cmd,cwd=tree,stdout=stream,stderr=subprocess.STDOUT)
    print(log.read_text(),flush=True)
    if status.returncode: sys.exit(status.returncode)
