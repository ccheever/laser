"""Build generated FFI as a sibling rlib so lower keeps forbid(unsafe_code)."""
from pathlib import Path
import os, re, runpy, shutil

def stage(tree,work,oracle):
    copy=work/'workspace'
    if not copy.exists():
        shutil.copytree(tree,copy,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    package=copy/'contract/lower'
    shutil.rmtree(package)
    shutil.copytree(tree/'contract/lower',package)
    ffi=copy/'asset-ffi'
    ffi.mkdir(exist_ok=True)
    (ffi/'Cargo.toml').write_text('[package]\nname="asset-ffi"\nversion="0.0.1"\nedition="2024"\n[lib]\npath="lib.rs"\n')
    # Observe entry in the generated wrappers only. Cargo still runs the
    # original inline and external tests without any fixture injection.
    def observed(m):
        return m[0]+"""
        static SEEN: std::sync::Once = std::sync::Once::new();
        SEEN.call_once(|| {
            if let Some(d) = std::env::var_os("ASSET_TRACE") {
                std::fs::File::create(std::path::Path::new(&d).join("%s")).unwrap();
            }
        });""" % m[1]
    code=(work/'abi/assets.rs').read_text()
    code,hits=re.subn(r'(?m)^pub fn (cl_\w+)\([^\n]*\{',observed,code)
    assert hits>0
    (ffi/'lib.rs').write_text(code)
    (ffi/'build.rs').write_text('''fn main(){
        println!("cargo:rustc-link-search=native={}",std::env::var("ASSET_LIB").unwrap());
        println!("cargo:rustc-link-lib=static=assets");
        println!("cargo:rerun-if-changed={}/libassets.a",std::env::var("ASSET_LIB").unwrap());
    }''')
    os.environ['ASSET_LIB']=str(work)
    with (package/'Cargo.toml').open('a') as f:
        f.write('\n[dependencies.asset-ffi]\npath="../../asset-ffi"\n')
    lock=(tree/'Cargo.lock').read_text()
    # Use the SVG provider's own runtime bridge with the common archive.
    svg=copy/'host/svg-file'
    shutil.rmtree(svg)
    shutil.copytree(tree/'host/svg-file',svg)
    (work/'svg.rs').write_text('pub use asset_ffi::ffi;\n')
    previous=Path.cwd()
    try:
        os.chdir(oracle.parent/'vendor/svg')
        runpy.run_path('oracle/integrate.py')['adapt'](svg,work)
    finally:
        os.chdir(previous)
    # Keep the provider snapshot intact. Check length conversions only
    # in its staged host bridge, without changing its test modules.
    for file in ['css','lib','lower']:
        path=svg/'src'/(file+'.rs')
        prefix,marker,tests=path.read_text().partition('#[cfg(test)]\nmod tests')
        prefix=re.sub(r'(buf|keys|values|doc\.warnings)\.len\(\) as u32',
            r'u32::try_from(\1.len()).expect("SVG offset exceeds u32")',prefix)
        prefix=re.sub(r'\b(rel|len) as u32\b',
            r'u32::try_from(\1).expect("SVG output exceeds u32")',prefix)
        path.write_text(prefix+marker+tests)
    (svg/'build.rs').unlink()
    with (svg/'Cargo.toml').open('a') as f:
        f.write('\n[dependencies.asset-ffi]\npath="../../asset-ffi"\n')
    for crate in ['contract-lower','exact-svg-file']:
        pos=lock.index('dependencies = [',lock.index(f'name = "{crate}"'))+len('dependencies = [')
        lock=lock[:pos]+'\n "asset-ffi",'+lock[pos:]
    (copy/'Cargo.lock').write_text(lock+'\n[[package]]\nname = "asset-ffi"\nversion = "0.0.1"\n')
    for shim in sorted((oracle/'adapter').glob('*.rs')):
        key=shim.stem
        path=package/'src'/('icons/confined.rs' if key=='confined' else shim.name)
        original=path.read_text()
        marker={'font_axes':'/// The `wght`','confined':'/// The bytes of','icon_svg':'/// The fix for a property',
                'icons':'impl Resolved'}.get(key)
        before=original[:original.index(marker)] if marker else ''
        if key=="icons":
            template=next(l for l in (oracle.parent/'icons.lsrk').read_text().splitlines() if l.startswith('const CL_ICONS_TEMPLATE:'))
            before+='pub(crate) const TEMPLATE:&str='+template.split('=b',1)[1]+';\n'
        match=re.search(r'#\[cfg\((?:all\()?test[^\n]*\]\n(?:pub\(crate\) )?mod tests',original)
        after=original[match.start():] if match else ''
        path.write_text(before+shim.read_text()+'\n'+after)
        assert path.read_text().endswith(after)
    return copy

def integrate(tree,work,oracle,run):
    from harvest import runtime
    stock=runtime(tree,work,oracle,run,'stock')
    copy=stage(tree,work,oracle)
    results={}
    for package in ['contract-lower','exact-core-eval']:
        cmd=['cargo','test','--offline','--locked','-p',package]
        trace=work/'trace'/package
        if trace.exists(): shutil.rmtree(trace)
        trace.mkdir(parents=True)
        os.environ['ASSET_TRACE']=str(trace)
        log=run(*cmd,cwd=copy,log=package)
        totals=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',log)
        assert totals and sum(int(n) for n,_ in totals)>0
        results[package]=dict(command=' '.join(cmd),passed=sum(int(n) for n,_ in totals),ignored=sum(int(n) for _,n in totals))
        print(results[package],flush=True)
        results[package]['entries']=sorted(p.name for p in trace.iterdir())
    trace=work/'trace'/'supplement'
    if trace.exists(): shutil.rmtree(trace)
    trace.mkdir()
    os.environ['ASSET_TRACE']=str(trace)
    adapted=runtime(copy,work,oracle,run,'adapted')
    assert stock==adapted, 'compare stock.log with adapted.log'
    entries=sorted(p.name for p in trace.iterdir())
    seen=set(entries+results['contract-lower']['entries'])
    assert {'cl_assets_sources','cl_assets_visit','cl_declare_color_profiles',
            'cl_font_axes_read','cl_declare_fonts','cl_icon_svg_read','cl_icons_draws',
            'cl_icons_home_leaves','cl_assets_home_action','cl_icons_read_confined','cl_images_hint','cl_assets_sound_step'} <= seen, seen
    results['supplement']=dict(command='rustc --edition=2024 runtime.rs with each Cargo artifact set',
        observations=len(stock.splitlines()),entries=entries)
    print(len(stock.splitlines()),'matching runtime observations,',len(seen),'distinct adapter calls',flush=True)
    return results

if __name__=='__main__':
    from check import tree,work,oracle,run
    integrate(tree,work,oracle,run)
