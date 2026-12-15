from pathlib import Path
import json,collections,os,re,subprocess,sys,shlex,shutil
from tree import tree
from skip import binding,skip_checks

def shared_modules(work,run):
    # The plan unit contains all of base text and digest. Cargo may pull
    # either rlib first. Retire only complete, redundant K objects from a
    # scratch copy, checking the union of public symbols before and after.
    def symbols(path):
        return set(re.findall(r'\bT _?(laser_\w+)',run('nm','-g',path)))
    image=work/'libwebimages.a'
    plan=symbols(work/'libimageplan.a')
    original=symbols(image)
    common=original & plan
    assert {'laser_base_compare','laser_base_sha256'} <= common
    assert all(n.startswith('laser_base_') or n=='laser_crypto_digest' for n in common)
    members=[]
    obj=work/'module.o'
    for name in dict.fromkeys(run('ar','t',image).splitlines()):
        if name.startswith('__.SYMDEF'): continue
        obj.write_bytes(subprocess.check_output(['ar','p',image,name]))
        exports=symbols(obj)
        if exports & common:
            assert exports<=common, (name,exports-common)
            members.append(name)
    local=work/'libwebentries.a'
    shutil.copyfile(image,local)
    run('ar','-ds',local,*members)
    assert symbols(local)==original-common
    print('Shared K exports linked once',len(common),flush=True)

def prepare(work,run):
    shared_modules(work,run)
    root=tree(work)
    manifest=root/'web/Cargo.toml'
    manifest.write_text(manifest.read_text().replace('[package]', '[package]\nbuild = "webimages_build.rs"'))
    build=root/'web/webimages_build.rs'
    shutil.copyfile(root/'web/build.rs',build)
    build.write_text(build.read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}", env!("IMAGE_WORK"));
    println!("cargo:rerun-if-changed={}/libimage_plan.rlib", env!("IMAGE_WORK"));
    println!("cargo:rerun-if-changed={}/libimage_k.rlib", env!("IMAGE_WORK"));'''))
    run('rustc','--crate-name','image_k','--edition=2021','--crate-type=rlib','-O',
        binding(work,'webimages'),'-L','native='+str(work),'-lstatic=webentries','-o',work/'libimage_k.rlib')
    run('rustc','--crate-name','image_plan','--edition=2021','--crate-type=rlib','-O',
        binding(work,'imageplan'),'-L','native='+str(work),'-lstatic=imageplan','-o',work/'libimage_plan.rlib')
    src=root/'web/src'
    lib=src/'lib.rs'
    def read(name):return Path('oracle/adapter',name+'.rs').read_text()
    lower=root/'contract/lower'
    # Keep a distinct build-script identity from the stock Rust harvest.
    cfg=lower/'Cargo.toml'
    cfg.write_text(cfg.read_text().replace('build = "build.rs"', 'build = "image_lower_build.rs"'))
    (lower/'image_lower_build.rs').write_text((lower/'build.rs').read_text().replace(
        'fn main() {', 'fn main() {\n    println!("cargo:rustc-link-search={}", env!("IMAGE_WORK"));\n    println!("cargo:rerun-if-changed={}/libimage_plan.rlib", env!("IMAGE_WORK"));'))
    lower_lib=lower/'src/lib.rs'
    lower_lib.write_text(lower_lib.read_text()+'\nextern crate image_plan;\n')
    hints=lower/'src/images.rs'
    old=hints.read_text()
    hints.write_text(old[:old.index('pub(crate) fn check_value(')]+read('hints')+old[old.index('#[cfg(test)]\npub(crate) mod tests'):])
    lib.write_text(lib.read_text()+'\n'+read('host'))
    for name in ['img_dims','media']:
        path=src/(name+'.rs')
        original=path.read_text()
        tests=original[original.index('#[cfg(test)]'):]
        path.write_text(read(name)+(read('decode') if name=='img_dims' else '')+'\n'+tests)
    asset=src/'assets.rs'
    original=asset.read_text()
    def part(a,b): return original[original.index(a):original.index(b)]
    body=original[:original.index('impl Stamp')]+part('#[derive(Clone)]\npub(crate) struct Fingerprint','impl Fingerprint')
    body+=read('cache')+part('#[derive(Default)]\npub(crate) struct Collected','impl Collected')
    body+=read('collect')+'\n'+read('paths')+'\n'
    body+=read('plan')+read('resource')+read('walk')
    body=body.replace('use exact_kernel_style::PropId;', '').replace('instructions, MAX_VALUE_DEPTH','instructions').replace('ActionsId, ArmsId, BindingKind,','ArmsId,').replace('Opcode, RegionKind,','Opcode,').replace('TypesId, Value,','TypesId,')
    body=body.replace('bytecode::{instructions},','').replace('instructions(p.code(code))','crate::image_instructions(p.code(code))')
    asset.write_text(body+'\n'+original[original.index('#[test]\nfn conditional_photos'):])
    return root

def target_counts(output):
    # browser_fixture spawns itself and prints the child's summary inside
    # a failed assertion. Only the enclosing test binary contributes counts.
    parts=re.split(r'(?m)(?=^ +(?:Running [^\n]+\.rs \(|Doc-tests ))',output)[1:]
    totals=dict(passed=0,failed=0,ignored=0,summaries=0)
    for part in parts:
        rows=re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',part)
        if rows:
            totals['summaries']+=1
            for key,n in zip(('passed','failed','ignored'),rows[-1]):
                totals[key]+=int(n)
    return totals

def run_suites(work,run,stage,clean,full):
    root=prepare(work,run)
    env=dict(os.environ,IMAGE_WORK=str(work),NODE_OPTIONS='--require='+str(Path('../oracle/tempdir.cjs').resolve()))
    runner=[sys.executable,'-B','../oracle/offline.py'] if sys.platform.startswith('linux') else []
    cmd=runner+['cargo','test','--offline','--locked','--no-fail-fast','--manifest-path',str(root/'Cargo.toml'),'-p']
    target='exact-static-web'
    runs=[('unit',[target,'--lib','--','--include-ignored','--skip','export_site_for_browser_test','img_dims::','media::tests::','image_hint_tests::','assets::conditional_photos']),
          ('root-assets',[target,'--test','root-assets'])]
    if full:
        meta=json.loads(run('cargo','metadata','--offline','--locked','--no-deps','--format-version','1','--manifest-path',root/'Cargo.toml'))
        package=next(p for p in meta['packages'] if p['name']==target)
        tests=[t['name'] for t in package['targets'] if t['test'] and t['kind']==['test']]
        assert tests and not any(t.get('required-features') for t in package['targets'])
        stage['targets']=tests
        runs.extend([('exact-session-verify',[['exact-session-verify']]),
                     (target,[[target,'--lib']]+[[target]+[arg for t in tests[i:i+6] for arg in ('--test',t)]
                                          for i in range(0,len(tests),6)]+[[target,'--doc']])])
    failures=[]
    for name,batches in runs:
        trace=work/(name+'.calls')
        trace.write_text('')
        testenv=dict(env,IMAGE_TRACE=str(trace))
        if name in ('unit','root-assets'):
            abi=work/(name+'.abi')
            abi.write_text('')
            testenv['IMAGE_ABI_TRACE']=str(abi)
        log=work/(name+'.log')
        codes=[]
        if isinstance(batches[0],str): batches=[batches]
        log.write_text('')
        for args in batches:
            label=clean(shlex.join(cmd+args))
            print(label,flush=True)
            stage['commands'].append(label)
            offset=log.stat().st_size
            with log.open('a') as stream:
                result=subprocess.run(cmd+args,stdout=stream,stderr=subprocess.STDOUT,env=testenv)
            codes.append(result.returncode)
            if name==target and '--test' in args:
                # The 86 test binaries together use over 12 GiB. Retire only
                # this batch's finished integration executables in scratch.
                output=log.read_bytes()[offset:].decode(errors='replace')
                for file in re.findall(r'(?m)^ +Running tests/.*? \((.+)\)$',output):
                    exe=Path(file).resolve()
                    if (Path(os.environ['CARGO_TARGET_DIR']).resolve() in exe.parents and
                        any(re.fullmatch(re.escape(t.replace('-','_'))+r'-[0-9a-f]+',exe.name) for t in args[2::2])):
                        exe.unlink(missing_ok=True)
        output=log.read_text(errors='replace')
        counts=target_counts(output)
        calls=collections.Counter(trace.read_text().splitlines())
        stage[name]=dict(counts,exits=codes,calls=sum(calls.values()))
        print(name,stage[name],flush=True)
        if name in ('unit','root-assets'): stage[name]['observed']=dict(sorted(calls.items()))
        if any(codes) or not counts['passed'] or not calls or (name==target and counts['summaries']!=len(tests)+2):
            failures.append(name)
            print(output[-1000:],flush=True)
            parts=re.split(r'(?m)(?=^ +(?:Running [^\n]+\.rs \(|Doc-tests ))',output)
            parts=[p for p in parts if 'test result: FAILED' in p or 'error:' in p]
            text=re.sub(r'(?m)^test [^\n]+ \.\.\. (?:ok|ignored[^\n]*)\n','',''.join(parts) or output)
            dst=Path('oracle/failures',name+'.txt')
            dst.parent.mkdir(exist_ok=True)
            dst.write_text(clean(text).rstrip()+'\n')
            from failures import compact
            compact(name)
        if name=='root-assets' and not failures:
            try:
                skip_checks(work,env,stage,clean)
            except Exception as error:
                failures.append('skip')
                stage['skip_failure']=clean(repr(error))
                print('K bypass audit failed',stage['skip_failure'],flush=True)
    stage['failed_suites']=failures
    if failures: raise RuntimeError('Integration failures '+str(failures))

def retry_docs(work,clean):
    """Retry rustdoc after any nested CLI build has finished changing artifacts."""
    results={}
    runner=[sys.executable,'-B','../oracle/offline.py'] if sys.platform.startswith('linux') else []
    for package in ('exact-static-web','exact-session-verify'):
        raw=(work/(package+'.log')).read_text(errors='replace')
        if 'error: doctest failed' not in raw or 'error[E0463]' not in raw: continue
        cmd=runner+['cargo','test','--offline','--locked','--manifest-path',str(work/'checkout/Cargo.toml'),'-p',package,'--doc']
        label=clean(shlex.join(cmd))
        print(label,flush=True)
        result=subprocess.run(cmd,capture_output=True,text=True,env=dict(os.environ,IMAGE_WORK=str(work)))
        output=clean(result.stderr+result.stdout)
        name='doc-retry-'+package+'.txt'
        Path('oracle/failures',name).write_text('\n'.join(x.rstrip() for x in output.rstrip().splitlines())+'\n')
        results[package]=dict(command=label,exit=result.returncode,output='oracle/failures/'+name)
        print(output[-380:],flush=True)
    (work/'doc-retry.json').write_text(json.dumps(results,indent=2)+'\n')
    if any(v['exit'] for v in results.values()): raise RuntimeError('rustdoc retry failed')

def retry_storage(work,clean):
    """Keep the original totals. Rerun whole test targets after scratch filled."""
    results={}
    raw=(work/'exact-static-web.log').read_text(errors='replace')
    runner=[sys.executable,'-B','../oracle/offline.py'] if sys.platform.startswith('linux') else []
    for part in re.split(r'(?m)(?=^ +(?:Running [^\n]+\.rs \(|Doc-tests ))',raw):
        match=re.match(r' +Running tests/([\w-]+)\.rs \(',part)
        if not match or 'No space left on device' not in part: continue
        name=match[1]
        trace=work/('retry-'+name+'.calls')
        trace.write_text('')
        env=dict(os.environ,IMAGE_WORK=str(work),IMAGE_TRACE=str(trace),
                 NODE_OPTIONS='--require='+str(Path('../oracle/tempdir.cjs').resolve()))
        cmd=runner+['cargo','test','--offline','--locked','--no-fail-fast','--manifest-path',
                    str(work/'checkout/Cargo.toml'),'-p','exact-static-web','--test',name]
        label=clean(shlex.join(cmd))
        print(label,flush=True)
        p=subprocess.run(cmd,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        dst=Path('oracle/failures','retry-'+name+'.txt')
        output=p.stdout[p.stdout.index('     Running tests/'):] if '     Running tests/' in p.stdout else p.stdout
        dst.write_text('\n'.join(line.rstrip() for line in clean(output).rstrip().splitlines())+'\n')
        results[name]=dict(command=label,exit=p.returncode,output=str(dst),original=target_counts(part),
                           retry=target_counts(output),calls=len(trace.read_text().splitlines()))
        print(name,results[name],flush=True)
    (work/'storage-retry.json').write_text(json.dumps(results,indent=2)+'\n')
