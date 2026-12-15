"""Install only the forwarding surface in an isolated copy of the reference."""
from collections import Counter
import os
from pathlib import Path
import re
import shutil
import subprocess


def prepare(work, rust, run):
    tree = work/'tree'
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(rust, tree, symlinks=True, dirs_exist_ok=True,
                    ignore=shutil.ignore_patterns('.git', 'target', 'node_modules'))
    lib = tree/'web/src/lib.rs'
    original = lib.read_text()
    assert original.count('pub mod route_embed;') == 1
    lib.write_text(original.replace('pub mod route_embed;',
                                   'pub extern crate web_embed_adapter as route_embed;'))
    # The generated unsafe ABI glue is compiled separately from the safe Rust crate.
    # Trace the observed entry after a successful call, only in this test build.
    adapter = Path('oracle/adapter/lib.rs').read_text()
    trace = work/'calls.tsv'
    trace.write_text('')
    for name in ('embed_adapter', 'shadow_css', 'light_scope_css'):
        start = adapter.index('pub fn '+name+'(')
        pos = adapter.index('    finish(dst, n)', start)
        adapter = adapter[:pos]+f'    observed("{name}");\n'+adapter[pos:]
    adapter += r"""
fn observed(entry: &str) {
    use std::io::Write;
    let mut trace = std::fs::OpenOptions::new().append(true).open(env!("TRACE")).unwrap();
    let line = format!("{}\t{}\n", std::thread::current().name().unwrap_or("-"), entry);
    trace.write_all(line.as_bytes()).unwrap();
}
"""
    src = work/'observed.rs'
    src.write_text(adapter)
    archive = work/'libweb_embed_adapter.rlib'
    run('rustc', '--edition=2021', '-O', '--crate-type=rlib', '--crate-name', 'web_embed_adapter',
        '-L', 'native='+str(work), '-l', 'static=webembed', src, '-o', archive,
        env=dict(os.environ, BINDINGS=str(work/'webembed.rs'), TRACE=str(trace)))
    build = tree/'web/build.rs'
    build.write_text(build.read_text().replace('fn main() {', '''fn main() {
    println!("cargo:rustc-link-search={}", env!("WEB_LIB_DIR"));
    println!("cargo:rerun-if-changed={}/libweb_embed_adapter.rlib", env!("WEB_LIB_DIR"));'''))
    return tree


def integrate(stage, work, rust, clean):
    def run(*cmd, **kwargs):
        stage['commands'].append(clean(' '.join(map(str, cmd))))
        subprocess.run(cmd, check=True, **kwargs)

    tree = prepare(work, rust, run)
    packages = ['exact-static-web', 'exact-web-routes-check']
    env = dict(os.environ, WEB_LIB_DIR=str(work), CARGO_PROFILE_TEST_DEBUG='0', RUST_TEST_THREADS='2')
    env['NODE_OPTIONS'] = '--require="'+str(Path('oracle/tempdir.cjs').resolve())+'"'
    env['CARGO_NET_OFFLINE'] = 'true'
    blocked = [
        'seeded_idle_client_does_not_block_server_shutdown',
        'seeded_client_hangup_keeps_the_next_request_alive',
        'opt_in_web_delivery_integrates_into_prepare_and_passes_webcrypto_rollback_suite',
    ] if env.get('WEB_NO_NETWORK', '1') == '1' else []
    stage['blocked_tcp'] = blocked
    failures = []
    for package in packages:
        cmd = ['cargo', 'test', '--offline', '--locked', '--no-fail-fast',
               '--manifest-path', str(tree/'Cargo.toml'), '-p', package]
        if package == 'exact-static-web' and blocked:
            cmd += ['--'] + [part for case in blocked for part in ('--skip', case)]
        stage['commands'].append(clean('CARGO_NET_OFFLINE=true NODE_OPTIONS=--require=$WEB/oracle/tempdir.cjs WEB_LIB_DIR=$TMPDIR CARGO_PROFILE_TEST_DEBUG=0 RUST_TEST_THREADS=2 '+' '.join(cmd)))
        print('Running', package, flush=True)
        log = work/(package+'.log')
        with log.open('w') as stream:
            result = subprocess.run(cmd, env=env, stdout=stream, stderr=subprocess.STDOUT)
        output = log.read_text()
        totals = Counter()
        for passed, failed, ignored in re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored', output):
            totals.update(passed=int(passed), failed=int(failed), ignored=int(ignored))
        stage[package] = dict(totals, exit=result.returncode)
        print(package, stage[package], flush=True)
        if result.returncode or not totals['passed']:
            errors = re.findall(r'(?ms)^failures:\n.*?^test result: FAILED[^\n]*', output)
            detail = clean('\n'.join(errors) if errors else output[-4000:])
            stage[package]['failure_output'] = detail
            failures.append(package)
    calls = Counter((work/'calls.tsv').read_text().splitlines())
    stage['observed_calls'] = dict(sorted(calls.items()))
    stage['complete'] = not (failures or blocked) and bool(calls)
    if failures or not calls:
        raise RuntimeError(f'Integration failed {failures}, observed {sum(calls.values())} K calls')


def bypass(work, run):
    here = work/'bypass'
    here.mkdir(exist_ok=True)
    (here/'adapter').mkdir(exist_ok=True)
    for name in ('vectors.tsv', 'bypass.rs'):
        shutil.copyfile(Path('oracle')/name, here/name)
    source = Path('oracle/adapter/lib.rs').read_text()
    entries = [
        ('pub fn shadow_css(', 'String::new()'),
        ('pub fn light_scope_css(', 'String::new()'),
        ('pub fn embed_adapter(', 'String::new()'),
        ('impl Default for HistoryMode', 'HistoryMode::Hash'),
        ('impl Default for EmbedBuild', 'Self { history: HistoryMode::Hash, custom_element: None }'),
    ]
    binary = here/'replay'
    refused = []
    for i in range(-1, len(entries)):
        body = source
        if i >= 0:
            anchor, early = entries[i]
            pos = source.index(anchor)
            if anchor.startswith('impl'):
                pos = source.index('fn default()', pos)
            at = source.index('{', pos)+1
            body = source[:at]+'\n    return '+early+';\n'+source[at:]
        (here/'adapter/lib.rs').write_text(body)
        run('rustc', '--edition=2021', here/'bypass.rs', '-L', work, '-lstatic=webembed',
            '-o', binary, env=dict(os.environ, BINDINGS=str(work/'webembed.rs')))
        log = run(binary, reject=i >= 0)
        if i >= 0:
            assert log.strip() == str(i), log
            refused.append(anchor)
    return refused
