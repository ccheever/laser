"""Build generated FFI as a sibling rlib so lower keeps forbid(unsafe_code)."""
from pathlib import Path
import json, os, re, runpy, shutil

def workspace(tree,work):
    copy=work/'workspace'
    if not copy.exists():
        shutil.copytree(tree,copy,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    package=copy/'contract/lower'
    shutil.rmtree(package)
    shutil.copytree(tree/'contract/lower',package)
    shutil.copyfile(tree/'Cargo.lock',copy/'Cargo.lock')
    svg=copy/'host/svg-file'
    shutil.rmtree(svg)
    shutil.copytree(tree/'host/svg-file',svg)
    return copy

# A successful FFI call with a different valid result must also be
# observable. This catches an adapter that only unwraps the status.
private_faults={
    'cl_icons_named': ('out_ret==0','out_ret=u32::MAX'),
    'cl_icons_used': ('out_ret','out_ret=false'),
    'cl_icons_is_refused': ('out_ret','out_ret=false'),
    'cl_icons_kept': ('out_ret>0 && out_ret!=u32::MAX','out_ret=0'),
    'cl_assets_icon_commit': ('out_ret && header[2]>0','header[2]=0'),
    'cl_assets_font_walk': ('leaves && out_ret>0','out_ret=0'),
    'cl_assets_measure': ('out_ret>>32!=4294967295','out_ret=0xffffffff00000000u64'),
    'cl_replace_family': ('answer.first()==Some(&91)','answer[0]=92'),
    'cl_assets_syntax_attrs': ('field==7 && data.starts_with(b"font-family")',"data[0]=b'x'"),
    'cl_assets_family_values': ('token && out_ret>0','out_ret=0'),
}
public_faults={
    'cl_assets_sound_key': ('out_ret==0','out_ret=u64::MAX'),
    'cl_assets_sound_step': ('out_ret==0','out_ret=8'),
    'cl_image_svg_paths': ('out_ret>0 && out_ret!=u32::MAX','out_ret=0'),
    'cl_assets_utf8': ('out_ret>0 && out_ret!=u32::MAX', "dst[0]=b'X'"),
    'cl_assets_sfnt_range': ('out_ret>0 && !table', 'out_ret=0'),
    'cl_assets_read_complete': ('out_ret==0 && published[0]>0', 'published[0]=0'),
    'cl_assets_read_open': ('out_ret==3 && !package', 'out_ret=0'),
    'cl_assets_plan_profile': ('out_ret==1','out_ret=0'),
    'cl_assets_plan_sound': ('result.len()==7 && result[4]>1','result[4]-=1'),
    'cl_assets_plan_family': ('out_ret>0 && out_ret!=u32::MAX', 'result[10]^=1;result[11]^=1'),
    'cl_assets_plan_stack': ('out_ret==2','result.swap(0,1)'),
    'cl_assets_sources': ('out_ret>0','out_ret=0'),
    'cl_assets_declarations': ('out_ret>0 && matches!(field,3|4)','out_ret=0'),
    'cl_declare_color_profiles': ('state[0]!=0','state[0]=0'),
}
corruptions={
    **private_faults, **public_faults,
    'cl_assets_text_page': ('out_ret>0 && out_ret!=u32::MAX', 'out_ret=0'),
    'cl_icon_svg_read': ('out_ret==0 && meta[1]>0', 'meta[1]=0'),
    'cl_sounds_parse': ('out_ret==0 && wav[0]>0','wav[0]-=1'),
    'cl_font_axes_read': ('out_ret>0 && out_ret<4','out_ret=0'),
    'cl_icons_read_confined': ('out_ret==0 && job[7]==0 && job[6]>0','job[6]=0'),
    'cl_assets_image_page': ('out_ret>=9 && expr.first()==Some(&0)', 'expr[..9].copy_from_slice(&[0,4,0,0,0,97,117,116,111]);out_ret=9'),
    'cl_images_check_value': ('out_ret>0','out_ret=0'),
}

def stage(tree,work,oracle):
    copy=workspace(tree,work)
    package=copy/'contract/lower'
    ffi=copy/'asset-ffi'
    ffi.mkdir(exist_ok=True)
    (ffi/'Cargo.toml').write_text('[package]\nname="asset-ffi"\nversion="0.0.1"\nedition="2024"\n[lib]\npath="lib.rs"\n')
    # Observe entry in the generated wrappers only. Cargo still runs the
    # original inline and external tests without any fixture injection.
    def observed(m):
        fault=''
        if m[1] in corruptions:
            cond,change=corruptions[m[1]]
            fault="""
        if std::env::var("ASSET_CORRUPT").as_deref()==Ok("%s") && %s {
            eprintln!("CORRUPT %s");
            %s;
        }""" % (m[1],cond,m[1],change)
        return m[0]+fault+"""
        static SEEN: std::sync::Once = std::sync::Once::new();
        SEEN.call_once(|| {
            if let Some(d) = std::env::var_os("ASSET_TRACE") {
                std::fs::write(std::path::Path::new(&d).join("%s"),
                    std::env::current_exe().unwrap().to_str().unwrap()).unwrap();
            }
        });""" % m[1]
    code=(work/'abi/assets.rs').read_text()
    code,hits=re.subn(r'(?ms)^pub fn (cl_\w+)\([^\n]*\{[^}]*?(?:(?!^}).)*?LaserError::from_status\(st\)\?;',observed,code)
    def bypass(m):
        return m[0]+"""
        if std::env::var("ASSET_SKIP").as_deref()==Ok("%s") {
            eprintln!("BYPASS %s");
            return Err(LaserError::ContractViolation);
        }""" % (m[1],m[1])
    code,seeds=re.subn(r'(?m)^pub fn (cl_\w+)\([^\n]*\{',bypass,code)
    assert hits==seeds and hits>0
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
    shutil.copy(oracle/'document.rs',package/'src/asset_document.rs')
    with (package/'src/lib.rs').open('a') as root:
        root.write('\nmod asset_document;\n')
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

def private(copy,oracle,run,label):
    package=copy/'contract/lower/src'
    shutil.copy(oracle/'private.rs',package/'asset_private.rs')
    with (package/'lib.rs').open('a') as f:
        f.write('\n#[cfg(test)] mod asset_private;\n')
    log=run('cargo','test','--offline','--locked','-p','contract-lower','--lib','asset_private',
            '--','--nocapture','--test-threads=1',cwd=copy,log=label)
    rows=re.findall(r'OBS (.*)',log)
    assert rows and any('forma-icon-duplicate' in row for row in rows),rows[:1]
    return rows

def tracing(work,package):
    trace=work/'trace'/package
    if trace.exists(): shutil.rmtree(trace)
    trace.mkdir(parents=True)
    os.environ['ASSET_TRACE']=str(trace)
    return trace

def require(expected,observed,where):
    missing=set(expected)-set(observed)
    if missing: raise AssertionError((where,'K bypassed',sorted(missing)))

def guard(oracle):
    spec=json.loads((oracle/'required.json').read_text())
    pattern=r'\b(?:k|asset_ffi)::(cl_\w+)\('
    calls=set()
    for file,names in spec['calls'].items():
        body=(oracle/'adapter'/file).read_text()
        found=set(re.findall(pattern,body))
        require(names,found,file)
        require(found,names,file)
        calls.update(found)
    return spec['entries'],calls

def skip(trace,names,run,cwd,arguments):
    # Replay the exact observing executable with one wrapper returning
    # before its FFI call. Require both the seeded branch and a test failure.
    for name in sorted(names):
        program=(trace/name).read_text()
        os.environ['ASSET_SKIP']=name
        os.environ.pop('ASSET_TRACE',None)
        try:
            log=run(program,*arguments,cwd=cwd,log='skip_'+name,fail=True)
            assert 'BYPASS '+name in log,name
        finally:
            del os.environ['ASSET_SKIP']

def private_replacements(trace,copy,run,original):
    for name in private_faults:
        program=(trace/name).read_text()
        os.environ['ASSET_CORRUPT']=name
        try:
            changed=run(program,'asset_private','--nocapture','--test-threads=1',
                        cwd=copy/'contract/lower',log='corrupt_'+name)
            assert 'CORRUPT '+name in changed and re.findall(r'OBS (.*)',changed)!=original,name
        finally:
            del os.environ['ASSET_CORRUPT']

def integrate(tree,work,oracle,run):
    from harvest import runtime
    expected,calls=guard(oracle)
    os.environ.pop('ASSET_CORRUPT',None)
    os.environ.pop('ASSET_SKIP',None)
    os.environ.pop('ASSET_TRACE',None)
    original=private(workspace(tree,work),oracle,run,'private_stock')
    stock=runtime(tree,work,oracle,run,'stock')
    copy=stage(tree,work,oracle)
    results={}
    for package in ['contract-lower','exact-core-eval']:
        cmd=['cargo','test','--offline','--locked','-p',package]
        trace=tracing(work,package)
        log=run(*cmd,cwd=copy,log=package)
        totals=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',log)
        assert totals and sum(int(n) for n,_ in totals)>0
        results[package]=dict(command=' '.join(cmd),passed=sum(int(n) for n,_ in totals),ignored=sum(int(n) for _,n in totals))
        print(results[package],flush=True)
        results[package]['entries']=sorted(p.name for p in trace.iterdir())
    # Do this before compiling the private test binary over the unit binary.
    remaining=calls-set(expected['private'])-set(expected['supplement'])
    require(remaining,results['contract-lower']['entries'],'unit')
    skip(work/'trace/contract-lower',remaining,run,copy/'contract/lower',['--test-threads=1'])
    for name in corruptions:
        if name in private_faults or name in public_faults: continue
        exe=(work/'trace/contract-lower'/name).read_text()
        os.environ['ASSET_CORRUPT']=name
        try:
            out=run(exe,'--test-threads=1',cwd=copy/'contract/lower',log='corrupt_'+name,fail=True)
            assert 'CORRUPT '+name in out and 'test result: FAILED' in out,name
        finally:
            del os.environ['ASSET_CORRUPT']
    trace=tracing(work,'supplement')
    adapted=runtime(copy,work,oracle,run,'adapted')
    assert stock==adapted, 'compare stock.log with adapted.log'
    # Compare the complete public plan after removing the marker.
    for name in public_faults:
        os.environ['ASSET_CORRUPT']=name
        try:
            changed=run('./adapted',log='corrupt_'+name)
            marker='CORRUPT '+name+'\n'
            assert marker in changed and changed.replace(marker,'')!=stock,name
            if name=='cl_assets_declarations':
                for item in ['lower-font-unreadable','lower-sound-unreadable']:
                    assert item in stock and item not in changed,item
        finally:
            del os.environ['ASSET_CORRUPT']
    entries=sorted(p.name for p in trace.iterdir())
    results['supplement']=dict(observations=len(stock.splitlines()),entries=entries)
    trace=tracing(work,'private')
    actual=private(copy,oracle,run,'private_adapted')
    assert original==actual,'compare private_stock.log and private_adapted.log'
    results['private']=dict(observations=len(actual),entries=sorted(p.name for p in trace.iterdir()))
    for suite,required in expected.items():
        require(required,results[suite]['entries'],suite)
    seen=set().union(*(v['entries'] for v in results.values()))
    require(calls,seen,'all suites')
    private_replacements(trace,copy,run,original)
    skip(trace,expected['private'],run,copy/'contract/lower',['asset_private','--test-threads=1'])
    skip(work/'trace/supplement',set(expected['supplement'])-set(expected['private']),run,work,[])
    results['refused_bypasses']=sorted(calls)
    results['refused_corruptions']=sorted(corruptions)
    print(len(stock.splitlines())+len(actual),'matching runtime observations,',len(seen),'distinct adapter calls',flush=True)
    return results

if __name__=='__main__':
    from check import tree,work,oracle,run
    integrate(tree,work,oracle,run)
