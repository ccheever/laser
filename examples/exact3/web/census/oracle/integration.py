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


def integrate(work, rust, stage, run, clean, quick):
    tree = work/'reference'
    if not tree.exists():
        shutil.copytree(rust, tree, symlinks=True, ignore=shutil.ignore_patterns('target','.git'))
    trace = overlay(work,tree,rust,run)
    env = dict(os.environ,WEB_LIB_DIR=str(work),
               NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    runner = []
    if sys.platform.startswith('linux'):
        runner = [sys.executable,'-B',str(Path('../oracle/offline.py').resolve())]
    packages = [('assigned',['--lib','--test','package_admission','--test','mechanism_matrix',
                 '--test','duo_lab_publication']), ('exact-web-routes-check',[]), ('exact-static-web',[])]
    if quick:
        packages = [('exact-static-web',['--lib','--','census_tests::','author::','admission::'])]
    failed = []
    for package,extra in packages:
        trace.write_text('')
        cmd = runner+['cargo','test','--offline','--locked','--no-fail-fast','-p',('exact-static-web' if package=='assigned' else package)]+extra
        label = clean(shlex.join(cmd))
        stage['commands'].append(label)
        print(label, flush=True)
        path = work/(package+'.log')
        with path.open('w') as f:
            p = subprocess.run(cmd,cwd=tree,env=env,stdout=f,stderr=subprocess.STDOUT)
        log = path.read_text()
        totals = collections.Counter()
        sections = re.split(r'(?m)(?=^ +(?:Running [^\n]+\.rs \(|Doc-tests ))',log)
        failures = []
        targets = {}
        for part in sections:
            summaries = re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',part)
            if summaries:
                passed,errors,ignored = map(int,summaries[-1])
                totals.update(passed=passed,failed=errors,ignored=ignored)
                targets[clean(part.splitlines()[0].strip().split(' (')[0])] = [passed,errors,ignored]
                if errors: failures.append(part)
        counts = collections.Counter(row.split('\t')[-1] for row in trace.read_text().splitlines())
        stage[package] = dict(totals,exit=p.returncode,targets=targets,observed=dict(sorted(counts.items())))
        print(package,stage[package],flush=True)
        if p.returncode or not totals['passed'] or not counts['web_census_finish']:
            failed.append(package)
            info = ''.join(failures) or log[-5000:]
            info = re.sub(r'(?m)^test [^\n]+ \.\.\. (?:ok|ignored[^\n]*)\n','',info)
            print(clean(info[-1800:]),flush=True)
            if not quick:
                dest = Path('oracle/failures')/(package+'.txt')
                dest.parent.mkdir(exist_ok=True)
                dest.write_text(clean(info).strip()+'\n')
                stage[package]['failure_output'] = str(dest)
    if failed:
        raise RuntimeError('Integration failed for '+', '.join(failed))
