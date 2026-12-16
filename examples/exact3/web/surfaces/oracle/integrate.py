import os,re,shutil,subprocess as sp
from pathlib import Path as P

adapter=P('oracle/adapter').resolve()

def link(d):
    sp.run(['rustc','--edition=2021','--crate-name=surfaces','--crate-type=rlib','-O',d/'abi/surfaces.rs',
            '-L',d,'-lstatic=surfaces','-o',d/'libsurfaces.rlib'],check=True)
    return ['--extern',f'surfaces={d}/libsurfaces.rlib']

def install(d,tree):
    root=d/'workspace'
    if not root.exists(): shutil.copytree(tree,root,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    src=root/'web/src'
    # Use only the verified output of active's K provider in the P2 read.
    shutil.copyfile(d/'active-auth.js',src/'auth.js')
    ref=tree/'web/src'
    mod=(ref/'sdui.rs').read_text()
    mod=mod[:mod.index('pub fn emit_module_js')]+(adapter/'module.rs').read_text()+(adapter/'brotli.rs').read_text()+mod[mod.index('#[cfg(test)]'):]
    stream=(ref/'sdui/stream.rs').read_text()
    stream=stream[:stream.index('/// Compute canonical')]+stream[stream.index('/// Build-closed'):stream.index('/// Emit the build')]+(adapter/'stream.rs').read_text()+stream[stream.index('#[cfg(test)]'): ]
    stream=stream.replace('build_document_csp_v2, ChunkCapabilities, CspError, DocumentCspPolicy','CspError')
    stream=stream.replace('use crate::sdui::{brotli_size, emit_module_js};','#[cfg(test)]\nuse crate::sdui::emit_module_js;')
    stream=re.sub('^use (?:base64|sha2).*\n','',stream,flags=re.M)
    bridge=(ref/'sdui/webview.rs').read_text()
    bridge=bridge.replace('use crate::sdui::brotli_size;', '')
    bridge=bridge[:bridge.index('pub fn webview_bridge_brotli_bytes')]+(adapter/'webview.rs').read_text()+bridge[bridge.index('#[cfg(test)]'):]
    paths=re.findall(r'include_str!\("sdui/(.*?\.mjs)"\)',mod)+['webview-bridge.mjs','exact-stream.mjs']
    assert len(paths)==8
    sp.run(['rustc','--edition=2021','-O',adapter/'assets.rs',*link(d),'-o',d/'assets'],check=True)
    values=sp.check_output([d/'assets',*[src/'sdui'/p for p in paths]],text=True).splitlines()
    names=['CHUNK1','CHUNK2','CHART','MATH','DIAGRAM','WEBVIEW_BRIDGE','EXACT_STREAM','COMBINED','COMBINED_WITH_CHART']
    limits=dict(zip(names,values))
    for path,text in [('sdui.rs',mod),('sdui/stream.rs',stream),('sdui/webview.rs',bridge)]:
        text=re.sub(r'pub const (\w+)_MAX_BROTLI: usize = [\d_]+;',lambda m:f'pub const {m[1]}_MAX_BROTLI: usize = {limits[m[1]]};',text)
        (src/path).write_text(text)
    shutil.copy(adapter/'publish.rs',src/'sdui/publish.rs')
    return root

def verify_sources(tree,root):
    original=tree/'web'
    adapted=root/'web'
    counts={}
    assert (adapted/'src/auth.js').read_bytes()==(original/'src/auth.js').read_bytes()
    counts['active_auth_bytes']=(adapted/'src/auth.js').stat().st_size
    for name,pattern in [('assets','src/sdui/*.mjs'),('rust_tests','tests/**/*.rs')]:
        files=list(original.glob(pattern))
        assert files
        for path in files:
            relative=path.relative_to(original)
            assert path.read_bytes()==(adapted/relative).read_bytes(),relative
        counts[name]=len(files)
    for path in ['src/sdui.rs','src/sdui/stream.rs','src/sdui/webview.rs']:
        a,b=[(r/path).read_text() for r in (original,adapted)]
        assert a[a.index('#[cfg(test)]'):]==b[b.rindex('#[cfg(test)]'):],path
    return dict(counts,unit_test_sections=3)

def totals(output):
    # Browser tests echo successful filtered child suites in panic output.
    counts=re.findall(r'^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; 0 measured; 0 filtered out;',output,re.M)
    return dict(suites=len(counts),**{k:sum(int(x[i]) for x in counts) for i,k in enumerate(['passed','failed','ignored'])})

def suite(d,root,package,extra):
    cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',package]+extra
    env=dict(os.environ,WEB_SURFACES_LIB=str(d),RUSTC_WRAPPER=str(adapter/'wrapper.py'),RUST_TEST_THREADS='2',
        RUSTDOCFLAGS=f'-L dependency={d} --extern surfaces={d}/libsurfaces.rlib')
    log=d/(package+'.log')
    with log.open('w') as f:
        p=sp.run(cmd,cwd=root,env=env,stdout=f,stderr=sp.STDOUT)
    output=log.read_text()
    result=dict(command=' '.join(cmd),code=p.returncode,**totals(output))
    if p.returncode: result['errors']=output[-1800:]
    print(result,flush=True)
    return result

def full(d,tree):
    root=install(d,tree)
    unchanged=verify_sources(tree,root)
    results={}
    for package in ['exact-static-web','exact-sdui-server','exact-web-bake']:
        results[package]=suite(d,root,package,[])
        output=(d/(package+'.log')).read_text()
        results[package]['failed_tests']=re.findall(r'^test (\S+) \.\.\. FAILED$',output,re.M)
        if package=='exact-static-web':
            results[package]['unchanged']=unchanged
            results[package]['p2']=len(re.findall(r'^test p2_.* \.\.\. ok$',output,re.M))
            results[package]['sdui']=len(re.findall(r'^test sdui::.* \.\.\. ok$',output,re.M))
            results[package]['playwright_available']=(root/'node_modules/playwright-core').exists()
    return results

if __name__=='__main__':
    import json
    d=P(os.environ['CARGO_TARGET_DIR'])/'surfaces'
    import p2_auth
    p2_auth.check(d)
    results=full(d,P(os.environ['RUST_TREE']))
    (d/'integrated.json').write_text(json.dumps(results,indent=2))
