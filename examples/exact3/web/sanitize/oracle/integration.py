"""Install the K bindings only into a disposable workspace. Keep libtest sources intact."""
import os
from collections import Counter
import json
from pathlib import Path
import re
import shlex
import subprocess
import sys

from capture import cases, copy, observe, paths, r, tree, w

# Reuse the web lead's log reader, including nested test processes.
import importlib.util
spec = importlib.util.spec_from_file_location('lead', '../oracle/integration.py')
lead = importlib.util.module_from_spec(spec)
spec.loader.exec_module(lead)


def poisoned(source):
    """Make every generated K call fail while the crate's POISON flag is set."""
    pattern = re.compile(r'(?m)^(pub fn \w+\([^\n]*\) -> Result<[^\n]*, LaserError> \{)$')
    calls = len(pattern.findall(source))
    assert calls>0
    return pattern.sub(r'\1\n    if crate::poisoned() { return Err(LaserError::Fail(99)); }',source), calls


def bindings(run):
    env = dict(os.environ,BINDINGS=str(w/'sanitize.rs'),URL_BINDINGS=str(w/'url.rs'))
    run('rustc','--edition=2021','-O','--crate-name','web_sanitize_k','--crate-type=rlib',
        'oracle/adapter/bindings.rs','-L',w,'-lstatic=sanitize','-o',w/'libweb_sanitize_k.rlib',env=env)
    poison = w/'poison'
    poison.mkdir(exist_ok=True)
    counts = {}
    for name in ['sanitize.rs','url.rs']:
        text, counts[name] = poisoned((w/name).read_text())
        (poison/name).write_text(text)
    run('rustc','--edition=2021','-O','--cfg','poison','--crate-name','web_sanitize_k','--crate-type=rlib',
        'oracle/adapter/bindings.rs','-L',w,'-lstatic=sanitize','-o',poison/'libweb_sanitize_k.rlib',
        env=dict(env,BINDINGS=str(poison/'sanitize.rs'),URL_BINDINGS=str(poison/'url.rs')))
    run('rustc','--edition=2021','oracle/adapter/constants.rs','-L',w,'-o',w/'constants')
    (w/'constants.rs').write_text(run(w/'constants'))


def adapter():
    return Path('oracle/adapter/mod.rs').read_text().replace(
        'include!(env!("SANITIZE_SCRIPT"));',Path('oracle/adapter/script.rs').read_text())


def install():
    copy()
    module = tree/'web/src/sanitize.rs'
    tail = module.read_text().split('#[cfg(test)]')[-1]
    module.write_text(observe(adapter())+'\n#[cfg(test)]'+tail)
    build = tree/'web/build.rs'
    build.write_text(build.read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}", env!("SANITIZE_DIR"));
    println!("cargo:rerun-if-changed={}/libweb_sanitize_k.rlib", env!("SANITIZE_DIR"));'''))
    for p in paths:
        assert (r/p).read_bytes()==(tree/p).read_bytes()


def offline():
    return [sys.executable,'-B','../oracle/offline.py'] if sys.platform.startswith('linux') else []


def session_temp(pkg):
    # The session broker adds a digest, pid and timestamp to the socket name.
    return w.parent if pkg.startswith('exact-session-') else w


def integrate(stage, clean, assigned=False):
    install()
    options = dict(os.environ,SANITIZE_DIR=str(w), SANITIZE_CONSTANTS=str(w/'constants.rs'),
                   CARGO_NET_OFFLINE='true',CARGO_PROFILE_TEST_DEBUG='0',RUST_TEST_THREADS='1',
                   TMPDIR=str(w),NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    stage['offline_sockets'] = bool(offline())
    stage['scope'] = 'assigned' if assigned else 'full'
    packages = ['exact-static-web','exact-session-verify','exact-session-web']
    prefix = 'assigned-' if assigned else ''
    for pkg in packages:
        options['TMPDIR'] = str(session_temp(pkg))
        trace = w/(prefix+pkg+'.calls')
        trace.write_text('')
        cmd = offline()+['cargo','test','--offline','--locked','--no-fail-fast','--manifest-path',str(tree/'Cargo.toml'),'-p',pkg]
        if assigned and pkg=='exact-static-web':
            cmd += ['--lib','--test','llp1184_regressions','--test','llp1184_web_p1',
                    '--','--exact',*sum(cases(),[])]
        stage['commands'].append(clean('TMPDIR='+options['TMPDIR']+' SANITIZE_DIR=$TMPDIR SANITIZE_CONSTANTS=$TMPDIR/constants.rs '
            'CARGO_NET_OFFLINE=true CARGO_PROFILE_TEST_DEBUG=0 RUST_TEST_THREADS=1 '
            'NODE_OPTIONS=--require=$GROUP/../oracle/tempdir.cjs SANITIZE_TRACE='+str(trace)+' '+shlex.join(cmd)))
        print('Running',pkg,flush=True)
        log = w/(prefix+pkg+'.log')
        with log.open('w') as stream:
            p = subprocess.run(cmd, env=dict(options,SANITIZE_TRACE=str(trace)),stdout=stream,stderr=subprocess.STDOUT)
        output = log.read_text()
        result = stage[pkg] = dict(lead.totals(output),exit=p.returncode)
        if p.returncode:
            result['failure_output'] = lead.diagnostics(prefix+pkg,output,clean)
        seen = Counter()
        requests = set()
        all_rows = set(Path('oracle/inputs.tsv').read_text().splitlines())
        group = set(sum(cases(),[]))
        with trace.open() as stream:
            for row in stream:
                case,request = row.rstrip('\n').split('\t',1)
                seen[case] += 1
                if case in group:
                    requests.add(request)
        result.update(calls=sum(seen.values()),tests_with_calls=len(seen))
        print(pkg,result,flush=True)
        if pkg=='exact-static-web':
            scoped = {}
            for path, names in zip(paths,cases()):
                outcomes = {}
                for name in names:
                    verdict = re.search(r'(?m)^test '+re.escape(name)+r' \.\.\. (ok|FAILED|ignored)',output)
                    outcomes[name] = dict(result=verdict[1] if verdict else 'missing',calls=seen[name])
                scoped[path] = outcomes
            result['assigned'] = scoped
            result['distinct_inputs'] = len(requests)
            diff = requests-all_rows
            result['unexpected_inputs'] = len(diff)
            result['assigned_calls'] = sum(seen[name] for name in group)
            result['assigned_with_calls'] = sum(seen[name]>0 for name in group)
            (w/'unexpected.tsv').write_text(''.join(row+'\n' for row in sorted(diff)))
    web = stage['exact-static-web']
    outcomes = [case for tests in web['assigned'].values() for case in tests.values()]
    stage['complete'] = (web['exit']==0 and web['assigned_calls']>0 and not web['unexpected_inputs']
                         and all(case['result']=='ok' for case in outcomes)
                         and all(stage[p]['exit']==0 and stage[p].get('passed') for p in packages[1:])
                         and any(stage[p]['calls']>0 for p in packages[1:]))


if __name__ == '__main__':
    def run(*cmd,**kwargs):
        return subprocess.check_output(cmd,text=True,**kwargs)
    def clean(s):
        for path in [str(w), str(Path(os.environ['CARGO_TARGET_DIR'])),str(Path.cwd()),os.environ['HOME']]:
            s=s.replace(path,'$WORK')
        return s
    stage = dict(commands=[])
    bindings(run)
    integrate(stage,clean)
    (w/'stage.json').write_text(json.dumps(stage,indent=2))
