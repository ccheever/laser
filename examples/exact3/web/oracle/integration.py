"""Install only the forwarding surface in an isolated copy of the reference."""
from collections import Counter
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys


def prepare(work, rust, run):
    tree = work/'linked'
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(rust, tree, symlinks=True, dirs_exist_ok=True,
                    ignore=shutil.ignore_patterns('.git', 'target'))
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
    for name, args in [('embed_adapter', '&(mode as u32).to_string(), initial_url'),
                       ('shadow_css', '"", css'), ('light_scope_css', 'app_hash, css')]:
        start = adapter.index('pub fn '+name+'(')
        pos = adapter.index('    finish(dst, n)', start)
        adapter = adapter[:pos]+f'    observed("{name}", {args});\n'+adapter[pos:]
    adapter += r"""
fn observed(entry: &str, key: &str, input: &str) {
    fn hex(s: &str) -> String {
        s.bytes().map(|b| format!("{b:02x}")).collect()
    }
    use std::io::Write;
    let mut trace = std::fs::OpenOptions::new().append(true).open(env!("TRACE")).unwrap();
    let line = format!("{}\t{}\t{}\t{}\n",
                       std::thread::current().name().unwrap_or("-"), entry, hex(key), hex(input));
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


def totals(output):
    # Some fixtures spawn another copy of their own binary. Count each
    # Cargo target's last libtest summary, including nonstandard check.rs.
    result = Counter()
    for part in sections(output):
        summaries = re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored', part)
        if summaries:
            passed, failed, ignored = map(int, summaries[-1])
            result.update(passed=passed, failed=failed, ignored=ignored)
    return dict(result)


def sections(output):
    return re.split(r'(?m)(?=^ +(?:Running [^\n]+\.rs \(|Doc-tests ))', output)[1:]


def diagnostics(package, output, clean):
    # Keep nested failures together with their complete enclosing target.
    parts = [s for s in sections(output) if 'test result: FAILED' in s or 'error: doctest failed' in s]
    detail = clean(''.join(parts) if parts else output)
    detail = re.sub(r'(?m)^test [^\n]+ \.\.\. (?:ok|ignored[^\n]*)\n', '', detail)
    path = Path('oracle/failures')/(package+'.txt')
    path.parent.mkdir(exist_ok=True)
    path.write_text('\n'.join(line.rstrip() for line in detail.splitlines()).rstrip()+'\n')
    return str(path)


def retry_report(command, output, code, clean):
    path = Path('oracle/failures/doc-retry.txt')
    path.write_text(clean(output).rstrip()+'\n')
    return dict(totals(output), command=clean(command), exit=code, output=str(path))


def integrate(stage, work, rust, clean, capture=False):
    def run(*cmd, **kwargs):
        stage['commands'].append(clean(' '.join(map(str, cmd))))
        subprocess.run(cmd, check=True, **kwargs)

    work = work.resolve()
    tree = prepare(work, rust, run)
    packages = ['exact-static-web']
    if not capture:
        packages.append('exact-web-routes-check')
    env = dict(os.environ, WEB_LIB_DIR=str(work), CARGO_PROFILE_TEST_DEBUG='0',
               TMPDIR=str(work), RUST_TEST_THREADS='2',
               CARGO_TARGET_DIR=str(work/'linked-target'))
    env['NODE_OPTIONS'] = '--require="'+str(Path('oracle/tempdir.cjs').resolve())+'"'
    env['CARGO_NET_OFFLINE'] = 'true'
    runner = []
    if env.get('WEB_NO_NETWORK') == '1':
        runner = [sys.executable, '-B', 'oracle/offline.py']
    stage['internet_sockets_disabled'] = bool(runner)
    failures = []
    for package in packages:
        cmd = runner + ['cargo', 'test', '--offline', '--locked', '--no-fail-fast',
                        '--manifest-path', str(tree/'Cargo.toml'), '-p', package]
        if capture:
            cmd += ['--lib', '--test', 'multi_window_1212', '--test', 'llp1184_web_p2',
                    '--test', 'route_conformance', '--', '--exact',
                    'web_keep::tests::web_keep_and_serve_immutable_assets_verified_in_bun_1240_006',
                    'p2_embed_build_combines_abort_signal_and_escapes_backslash_in_by_id',
                    'embedded_memory_and_hash_history_adapters_and_shadow_css_isolate_host_page',
                    'first_class_embed_build_emits_isolated_es_module_without_host_leaks_1212_002',
                    'web_emitted_routing_matches_rust_oracles_and_refuses_seeded_drifts']
        stage['commands'].append(clean('CARGO_TARGET_DIR=$TMPDIR/linked-target CARGO_NET_OFFLINE=true NODE_OPTIONS=--require=$WEB/oracle/tempdir.cjs WEB_LIB_DIR=$TMPDIR CARGO_PROFILE_TEST_DEBUG=0 RUST_TEST_THREADS=2 '+' '.join(cmd)))
        print('Running', package, flush=True)
        log = work/(('capture-' if capture else 'linked-')+package+'.log')
        with log.open('w') as stream:
            result = subprocess.run(cmd, env=env, stdout=stream, stderr=subprocess.STDOUT)
        output = log.read_text()
        stage[package] = dict(totals(output), exit=result.returncode)
        print(package, stage[package], flush=True)
        if package == 'exact-static-web':
            group = re.search(r'(?ms)Running tests/multi_window_1212.rs .*?^test result: [^\n]+', output)
            if group:
                stage['lead_suite'] = group[0].splitlines()[-1]
        if result.returncode or not stage[package].get('passed'):
            stage[package]['failure_output'] = diagnostics(package, output, clean)
            failures.append(package)
    if not capture and 'error: doctest failed' in (work/'linked-exact-static-web.log').read_text():
        cmd = runner + ['cargo', 'test', '--offline', '--locked', '--no-fail-fast',
                        '--manifest-path', str(tree/'Cargo.toml'), '-p', packages[0], '--doc']
        p = subprocess.run(cmd, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        (work/'linked-doc.log').write_text(p.stdout)
        stage['doc_retry'] = retry_report(' '.join(cmd), p.stdout, p.returncode, clean)
    calls = Counter()
    styles = set()
    vectors = {tuple(row.split('\t')[:3]) for row in Path('oracle/vectors.tsv').read_text().splitlines()}
    missing = set()
    for line in (work/'calls.tsv').read_text().splitlines():
        case, entry, arg, data = line.split('\t')
        calls[case+'\t'+entry] += 1
        op = {'light_scope_css': 'light', 'shadow_css': 'shadow', 'embed_adapter': 'history'}[entry]
        key = bytes.fromhex(arg).decode() if op == 'history' else arg
        if not capture and (op, key, data) not in vectors:
            missing.add(case)
        if entry == 'light_scope_css':
            styles.add(arg+'\t'+data+'\n')
    stage['observed_calls'] = dict(sorted(calls.items()))
    if missing:
        failures.append('observed inputs missing from vectors in '+str(sorted(missing)))
    rows = ''.join(sorted(styles))
    file = Path('oracle/indirect.tsv')
    if capture and rows:
        file.write_text(rows)
    if not rows or rows != file.read_text():
        failures.append('indirect CSS inputs differ from recorded inputs')
    stage['complete'] = not (failures or capture) and bool(calls)
    if not capture and any(name in failures for name in packages):
        # The control comparison never changes the original verdict.
        from controls import compare
        try:
            compare(work, dict(env, CARGO_TARGET_DIR=str(work.parent)), runner, clean)
        except Exception as error:
            failures.append('stock control: '+str(error))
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
