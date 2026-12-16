"""Install a scratch-only ABI adapter. The upstream tests stay intact."""
import collections
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys


def overlay(work, tree, rust, run):
    web = tree/'web'
    for path in ['src/lib.rs','src/census.rs','src/admission.rs','build.rs']:
        shutil.copyfile(rust/'web'/path, web/path)
    lib = web/'src/lib.rs'
    lib.write_text(lib.read_text()+'\nextern crate web_census_adapter as web_k;\n')
    # This crate forbids unsafe code. Keep compiler-generated bindings in their own rlib.
    build = web/'build.rs'
    build.write_text(build.read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}", env!("WEB_LIB_DIR"));
    println!("cargo:rerun-if-changed={}/libweb_census_adapter.rlib", env!("WEB_LIB_DIR"));'''))
    census = web/'src/census.rs'
    body = census.read_text()
    start = body.index('    pub fn one_handler(')
    end = body.index('\n}', start)
    census.write_text(body[:start]+body[end:]+'\n'+Path('oracle/adapter/census.rs').read_text())
    admission = web/'src/admission.rs'
    if Path('oracle/adapter/admission.rs').exists():
        from install import install
        install(admission, census)
        cache=web/'src/activation_cache.rs'
        before=cache.read_text()
        for field in ['emitted','document_handlers']:
            old=f"{field}: BTreeMap<String, BTreeSet<&'static str>>,"
            assert before.count(old)==1
            before=before.replace(old,f"{field}: Vec<(String, Vec<&'static str>)>,")
        cache.write_text(before)
    trace = work/'calls.tsv'
    trace.write_text('')
    bindings = (work/'webcensus.rs').read_text()
    # One record per exercised binding per test thread, only after success.
    bindings = re.sub(r'(pub fn (web_\w+)\(.*?LaserError::from_status\(st\)\?;)',
                      r'\1\nsuper::observed("\2");', bindings, flags=re.S)
    bindings += r'''
fn observed(name: &'static str) {
    use std::io::Write;
    thread_local! {
        static OBSERVED: std::cell::RefCell<std::collections::HashSet<&'static str>> = Default::default();
    }
    if OBSERVED.with(|s| s.borrow_mut().insert(name)) {
        let mut out = std::fs::OpenOptions::new().append(true).open(env!("TRACE")).unwrap();
        let row = format!("{}\t{}\n", std::thread::current().name().unwrap_or("-"), name);
        out.write_all(row.as_bytes()).unwrap();
    }
}
'''
    src = work/'observed.rs'
    src.write_text(bindings)
    run('rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','web_census_adapter',
        '-L','native='+str(work),'-l','static=webcensus',src,'-o',work/'libweb_census_adapter.rlib',
        env=dict(os.environ,TRACE=str(trace)))
    return trace


def suites(tree, run):
    manifest = json.loads(run('cargo','metadata','--offline','--locked','--no-deps',
                              '--format-version','1',cwd=tree))
    def paths(package):
        crate=next(p for p in manifest['packages'] if p['name']==package)
        root=Path(crate['manifest_path']).parent
        out={}
        for t in crate['targets']:
            if not t['test']: continue
            assert t['kind'] in [['lib'],['test']]
            prefix='Running unittests ' if t['kind']==['lib'] else 'Running '
            src=Path(t['src_path']).relative_to(root).as_posix()
            out[t['name']]=prefix+src
        assert out and len(out)==len(set(out.values()))
        return out
    web='exact-static-web'
    dep='exact-web-routes-check'
    targets=paths(web)
    lib=targets.pop('exact_static_web')
    own = ['package_admission','mechanism_matrix','duo_lab_publication']
    def flags(group):
        return [arg for name in group for arg in ('--test',name)]
    rest=sorted(targets.keys()-set(own))
    assert len(rest)+len(own)==len(targets)
    yield 'assigned',web,['--lib']+flags(own),{lib,*(targets[n] for n in own)}
    yield 'dependent',dep,[],set(paths(dep).values())
    # Each linked test image is about 160 MiB. Release batches as they finish.
    for i in range(0,len(rest),12):
        batch=rest[i:i+12]
        yield 'web-%02d'%i,web,flags(batch),{targets[n] for n in batch}
    yield 'docs',web,['--doc'],{'Doc-tests exact_static_web'}


def check_batch(entry, wanted, previous):
    seen=entry['targets'].keys()-previous
    if seen!=wanted:
        entry.setdefault('incomplete',[]).extend(sorted(wanted-seen))
        entry['incomplete'].extend('unexpected '+name for name in sorted(seen-wanted))


def release_images(log):
    target = Path(os.environ['CARGO_TARGET_DIR']).resolve()/'debug'
    for binary in re.findall(r'(?m)^ +Running [^\n]+\.rs \(([^\n]+)\)$',log):
        exe = Path(binary)
        if (exe.is_absolute() and target in exe.resolve().parents and exe.is_file()
                and not exe.is_symlink() and os.access(exe, os.X_OK)):
            exe.unlink()


def record(label, package, log, code, traces, stage, clean):
    entry = stage.setdefault(package,dict(passed=0,failed=0,ignored=0,targets={},observed={},exits={}))
    entry['exits'][label] = code
    sections = re.split(r'(?m)(?=^ +(?:Running [^\n]+\.rs \(|Doc-tests ))',log)
    failures = []
    completed=0
    for part in sections:
        summaries = re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',part)
        if summaries:
            completed+=1
            values = list(map(int,summaries[-1]))
            for name,value in zip(['passed','failed','ignored'],values):
                entry[name] += value
            target = clean(part.splitlines()[0].strip().split(' (')[0])
            assert target not in entry['targets'], target
            entry['targets'][target] = values
            if values[1]: failures.append(part)
    if not completed or code!=(101 if failures else 0):
        entry.setdefault('incomplete',[]).append(label)
    counts = collections.Counter(entry['observed'])
    counts.update(row.split('\t')[-1] for row in traces.split('\n') if '\tweb_' in row)
    entry['observed'] = dict(sorted(counts.items()))
    if code or failures:
        info = ''.join(failures) or log[-5000:]
        info = re.sub(r'(?m)^test [^\n]+ \.\.\. (?:ok|ignored[^\n]*)\n','',info)
        info = '\n'.join(l.rstrip() for l in clean(info).splitlines()).strip()
        dest = Path('oracle/failures')/(package+'.txt')
        dest.parent.mkdir(exist_ok=True)
        with dest.open('a' if 'failure_output' in entry else 'w') as out:
            print(info,file=out)
        entry['failure_output'] = str(dest)
    print(label,code,entry['passed'],entry['failed'],entry['ignored'],flush=True)


def command(package, extra):
    runner = []
    if sys.platform.startswith('linux'):
        runner = [sys.executable,'-B',str(Path('../oracle/offline.py').resolve())]
    return runner+['cargo','test','--offline','--locked','--no-fail-fast','-p',package]+extra


def execute(work, tree, label, cmd, **extra):
    env = dict(os.environ,**extra,WEB_LIB_DIR=str(work),
               NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    path = work/(label+'.log')
    with path.open('w') as f:
        p = subprocess.run(cmd,cwd=tree,env=env,stdout=f,stderr=subprocess.STDOUT)
    log = path.read_text()
    if label.startswith('web-'):
        release_images(log)
    return log,p.returncode


def finish(stage):
    failed = []
    for name in ['exact-static-web','exact-web-routes-check']:
        suite = stage[name]
        required = {'web_census_'+suffix for suffix in
                    ('admit','claims','finish','handler_count','record','plan','repeated','static','surface','heads')}
        if name == 'exact-static-web':
            required.update('web_census_'+suffix for suffix in
                            ('issue','apply','change','site','owner','refuse','hint','diagnostics','replacements','data','events','entries','delta','quoted'))
        suite['missing_bindings'] = sorted(required-set(suite['observed']))
        comparison=suite['stock_comparison']
        if (suite['missing_bindings'] or suite.get('incomplete') or not suite['passed']
                or comparison['unmatched'] or len(comparison['mixed'])!=suite['failed']
                or not suite['observed'].get('web_census_finish')):
            failed.append(name)
    failed.extend(case for case,row in stage.get('opt_in',{}).items() if 'failure_output' in row)
    if stage.get('opt_in_error'):
        failed.append('opt-in tests')
    if stage.get('editor_error'):
        failed.append('editor probe')
    if failed:
        raise RuntimeError('Integration failed for '+', '.join(failed))


def integrate(work, rust, stage, run, clean):
    from repro import check
    stage['missing_inputs'] = check(work)
    tree = work/'reference'
    from scratch import refresh
    refresh(rust,tree)
    (tree/'target').mkdir(exist_ok=True)
    trace = overlay(work,tree,rust,run)
    for label,package,extra,wanted in suites(tree,run):
        trace.write_text('')
        cmd = command(package,extra)
        stage['commands'].append(clean(shlex.join(cmd)))
        print(stage['commands'][-1],flush=True)
        log,code = execute(work,tree,label,cmd)
        previous=set(stage.get(package,{}).get('targets',{}))
        record(label,package,log,code,trace.read_text(),stage,clean)
        check_batch(stage[package],wanted,previous)
        (work/'integration-progress.json').write_text(json.dumps(stage,indent=2)+'\n')
        if label == 'assigned' and stage[package]['passed']:
            from assigned import cases
            stage['assigned'] = cases(log,trace.read_text())
    from assigned import hourly
    try:
        if 'assigned' not in stage:
            raise RuntimeError('No assigned library or test binaries')
        hourly(work,tree,(work/'assigned.log').read_text(),stage,trace,clean)
    except Exception as error:
        stage['opt_in_error'] = clean(repr(error))
    from editor import compare
    try:
        compare(work,stage,run)
    except Exception as error:
        stage['editor_error'] = clean(repr(error))
    finally:
        # Preserve the package results even when the separate probe fails.
        for package in ['exact-static-web','exact-web-routes-check']:
            stage[package]['bindings_seen'] = len(stage[package]['observed'])
    from stock import compare as compare_stock
    compare_stock(work,stage,clean)
    finish(stage)
