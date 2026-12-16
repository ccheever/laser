from pathlib import Path
import os, re, shutil, subprocess, json, hashlib
from collections import Counter

def install(root, work):
    from adapter import policy, providers
    # Expose the same read operation used by Manifest::read, retaining the
    # bytes it already returns. The original reader body stays unchanged.
    reader=root/'contract/cli/src/manifest.rs'
    decl='pub(crate) fn read_with_source('
    assert reader.read_text().count(decl)==1
    reader.write_text(reader.read_text().replace(decl,'/// Read the manifest with the bytes it parsed.\n    pub fn read_with_source('))
    providers.install(root/"apple/tool")
    policy.install(root)
    lib=root/'apple/tool'
    source=Path('oracle/adapter')
    shutil.copyfile(source/'build.rs',lib/'build.rs')
    shutil.copyfile(source/'products.rs',lib/'src/build/products.rs')
    trace_bindings(work)

def trace_bindings(work):
    # Collect calls at the generated binding after a successful K return.
    path=work/'abi/products.rs'
    text=path.read_text()
    def record(m):
        return m[0].replace('Ok(out_ret)', '''
    if let Some(file)=std::env::var_os("PRODUCTS_TRACE") {
        use std::io::Write;
        let mut log=std::fs::OpenOptions::new().create(true).append(true).open(file).unwrap();
        log.write_all(b"'''+m[1]+'''\\n").unwrap();
    }
    Ok(out_ret)''')
    traced=re.sub(r'pub fn (at_\w+)\([^\n]+\{\n(?:[^\n]*\n)*?    Ok\(out_ret\)',record,text)
    if traced==text: raise ValueError('no binding trace')
    path.write_text(traced)

def run(work):
    tree=Path(os.environ['RUST_TREE']).resolve()
    root=work/'overlay'
    if not (root/'Cargo.lock').exists():
        shutil.copytree(tree,root,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    target=root/'target'
    target.mkdir(exist_ok=True)
    env=dict(os.environ,PRODUCTS_LIB=str(work),EXACT_HOURLY_PRODUCTS=str(work/'hourly'),
             EXACT_HOURLY_SHARED_PRODUCTS='', CARGO_NET_OFFLINE='true')
    suites=[['-p','exact-apple-tool','--test','origin_startup'],
            ['-p','exact-apple-tool','--lib','--','build::origin_tests::','build::origin_product_tests::','tests::build_request_checks_the_plan_before_prebuilding'],
            ['-p','exact-session-ios','--lib','--','resident_tests::caltrain::'],
            ['-p','exact-apple-tool','--test','box_shadow'],
            ['-p','exact-apple-tool','--test','open_url'],
            ['-p','exact-apple-tool','--test','native_bar_identifiers']]
    results={}
    for mode in ['stock','linked']:
        lib=root/'apple/tool'
        if mode=='stock':
            (lib/'build.rs').unlink(missing_ok=True)
            (lib/'src/build/product_inputs.rs').unlink(missing_ok=True)
            reader='contract/cli/src/manifest.rs'
            if (tree/reader).read_bytes()!=(root/reader).read_bytes():
                shutil.copyfile(tree/reader,root/reader)
            for name in ['src/build/products.rs','src/build.rs']:
                shutil.copyfile(tree/'apple/tool'/name,lib/name)
        else: install(root,work)
        results[mode]=[]
        for index,suite in enumerate(suites):
            trace=work/f'{mode}-{index}.calls'
            trace.unlink(missing_ok=True)
            command=['cargo','test','--locked','--offline',*suite]
            if '--' not in command: command+=['--']
            command+=['--test-threads=1']
            print(mode,' '.join(command),flush=True)
            p=subprocess.run(command,cwd=root,env=dict(env,PRODUCTS_TRACE=str(trace)),capture_output=True,text=True)
            (work/f'{mode}-{index}.log').write_text(p.stdout+p.stderr)
            stats=re.search(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',p.stdout)
            if not stats: raise RuntimeError(p.stderr[-2400:])
            passed,failed,ignored=map(int,stats.groups())
            failures=re.findall(r'^test (\S+) \.\.\. FAILED$',p.stdout,re.M)
            assert failed==len(failures) and passed>0
            output=p.stdout.split('failures:\n',1)[1].split('\nfailures:')[0].strip() if failed else ''
            row=dict(command=' '.join(command),exit=p.returncode,passed=passed,failed=failures,
                ignored=ignored,output=output.replace(str(root),'$OVERLAY'),
                calls=Counter(trace.read_text().splitlines()) if trace.exists() else {})
            results[mode].append(row)
            print(row,flush=True)
    for a,b in zip(results['stock'],results['linked']):
        assert (a['passed'],a['failed'],a['ignored'])==(b['passed'],b['failed'],b['ignored'])
        assert b['calls'],b
        assert a['output']==b['output'] and a['exit']==b['exit']
    for entry in ['at_build_at','at_products_inputs','at_products_manifest','at_recorded_canvas_check_plan']:
        assert results['linked'][1]['calls'].get(entry,0)>0,entry
    # The compile-only products reach the K feature lattice and session
    # constructor with the real providers and the iOS simulator SDK.
    for entry in ['at_products_features','at_products_create','at_products_worker','at_products_declaration']:
        for suite in results['linked'][3:]:
            assert suite['calls'].get(entry,0)>0,entry
    Path('integration.json').write_text(json.dumps(results,indent=2)+'\n')
    return results
