"""Put only the runtime adapter and generated ABI into an isolated Cargo tree."""
import csv
import json
import sys
import os
import re
import shutil
from pathlib import Path
import subprocess


def refresh_stock(tree,dest):
    # copytree preserves the pin's older mtimes. Cargo can then reuse the
    # previous adapter's newer build script from a shared target directory.
    # Refresh only the scratch entry points, keeping every byte identical.
    for rel in ('cli/build.rs','cli/src/lib.rs','cli/src/main.rs'):
        p=dest/rel
        assert not p.is_symlink() and not p.samefile(tree/rel)
        assert p.read_bytes()==(tree/rel).read_bytes()
        p.touch()


def builder(oracle,work,module="joined"):
    env=dict(os.environ,XCLI_BINDINGS=str(work/'abi'/f'{module}.rs'))
    binary=work/'compile-table'
    subprocess.run(['rustc','--edition=2021','-Awarnings','-O',
                    oracle.parent/'catalog/oracle/adapter/build.rs','-L',work,
                    '-lstatic=manual','-o',binary],env=env,check=True)
    return binary


def install_model(fix,target):
    original=target.read_text()
    # Keep the Rust types and original test declaration. K assigns all item fields.
    body=original[:original.index('impl Outcome {')]
    body+=original[original.index('/// An edit of a record'):original.index("impl<'a> Item<'a> {")]
    body+=original[original.index('/// The items of one file'):original.index('/// The items grouped')]
    body+=original[original.index('/// How many items'):original.index('pub fn counts(')]
    tests=original[original.index('#[cfg(test)]'):]
    shutil.copy(fix/'loan.rs',target.parent)
    target.write_text(body+(fix/'model.rs').read_text()+'\n'+tests)
    assert target.read_text().endswith(tests)


def install_fix(oracle,src):
    install_model(oracle.parent/'fix/oracle/adapter',src/'ops/fix/model.rs')
    for part in ['file.rs','edit.rs']:
        shutil.copy(oracle.parent/'fix/oracle/adapter'/part,src/'ops/fix')
    controller=src/'ops/fix.rs'
    original=controller.read_text()
    prefix=original[:original.index('fn malformed(')]
    prefix=prefix.replace('struct Records {','mod decode;\nstruct Records {\n    selected: Vec<u8>,')
    shutil.copy(oracle.parent/'fix/oracle/adapter/decode.rs',src/'ops/fix')
    prefix+=(oracle.parent/'fix/oracle/adapter/input.rs').read_text()+'\n'
    suffix=original[original.index('pub fn run('):]
    suffix=suffix.replace('Records { records, producer }','Records { records, producer, selected }')
    start=suffix.index('    let records: Vec<&Diagnostic>')
    end=suffix.index('    Envelope {',start)
    suffix=suffix[:start]+"""    let (records, asked, loan) = schedule_bytes(&records, &request.cwd, &selected);
    let items = decide(&records, asked, &loan, dry_run);
"""+suffix[end:]
    controller.write_text(prefix+(oracle.parent/'fix/oracle/adapter/schedule.rs').read_text()+'\n'+suffix)
    replacement=src/'ops/fix/replace.rs'
    original=replacement.read_text()
    tests=original[original.index('#[cfg(test)]'):]
    replacement.write_text((oracle.parent/'fix/oracle/adapter/replace.rs').read_text()+'\n'+tests)
    assert replacement.read_text().endswith(tests)


def install(oracle, work, dest):
    src = dest / 'cli/src'
    impl = (src/'spec.rs').read_text()
    for family, name in enumerate(['ArgKind', 'SideEffect', 'Progress', 'Cancellation']):
        a = impl.index('impl ' + name + ' {')
        b = impl.index('\n}', a)+2
        impl = impl[:a] + f"""impl {name} {{
    pub fn word(self) -> &'static str {{
        crate::bridge::word({family}, self as u32)
    }}
}}""" + impl[b:]
    impl = impl[:impl.index('impl OpSpec {')] + """impl OpSpec {
    pub fn writes(&self) -> bool { crate::bridge::writes(self) }
    pub fn usage(&self) -> String { crate::bridge::usage(self) }
}
"""
    (src/'spec.rs').write_text(impl)
    (src/'help.rs').write_text('pub use crate::bridge::{parser_refusals, top, total_bytes, verb};\n')
    (src/'reference.rs').write_text('pub use crate::bridge::page;\n')
    with (src/'lib.rs').open('a') as f:
        f.write('\nmod bridge;\n')
    bindings(oracle, work, src, "joined")
    process=oracle.parent/'process/oracle/adapter'
    main=src/'lib.rs'
    text=main.read_text()
    text=text[:text.index("use std::ffi::OsString;")]+text[text.index('pub const VERSION:'):text.index('/// The row for a verb.')]
    main.write_text(text+"""mod bridge;
mod args;
mod invoke;
mod process_records;
mod process_emit;
pub use process_records::{public_location,internal,output_failed,panic_record};
pub use process_emit::emit;
pub use invoke::{operation,run,run_os,main};
pub fn build_signing_unavailable(host: &str) -> exact_diag::Diagnostic {
    ops::release::signing_unavailable(host)
}
""")
    for name in ['args','invoke','provider','render','loan']:
        shutil.copy(process/(name+'.rs'),src)
    shutil.copy(process/'emit.rs',src/'process_emit.rs')
    shutil.copy(process/'panic.rs',src/'process_records.rs')
    launch=oracle.parent/'launch/oracle/adapter'
    with main.open('a') as f:
        f.write("\n#[doc(hidden)] pub mod launch_abi;\n")
    shutil.copy(launch/'abi.rs',src/'launch_abi.rs')
    with (src/'render.rs').open('a') as f:
        f.write((launch/'publish.rs').read_text())
    web=src/'static_web.rs'
    stock=web.read_text()
    web.write_text((launch/'web.rs').read_text()+'\n'+(launch/'web_main.rs').read_text()+'\n'+stock[stock.index('#[cfg(test)]'):])
    shutil.copy(launch/'session.rs',src/'session.rs')
    shutil.copy(launch/'delegate.rs',src/'delegate.rs')
    shutil.copy(launch/'entry.rs',src/'main.rs')
    for name,tui in [('dev_preflight','false'),('tui','true')]:
        (src/(name+'.rs')).write_text('pub fn main() { crate::delegate::run('+tui+'); }\n')
    parser=oracle.parent/'parse/oracle/adapter'
    original=(src/'parse.rs').read_text()
    # Keep the embedded Rust tests verbatim.
    tests=original[original.index('#[cfg(test)]'):]
    (src/'parse.rs').write_text((parser/'parse.rs').read_text()+'\n'+tests)
    modules=src/'ops/mod.rs'
    declarations=modules.read_text().split('#[cfg(not(unix))]')[0]
    modules.write_text(declarations+(parser/'ops.rs').read_text())
    # Both handlers receive the original Request. Only foreign constructors,
    # type conversion and finite scratch allocation stay in Rust.
    for adapter in ['catalog.rs','schema.rs']:
        shutil.copy(oracle.parent/'catalog/oracle/adapter'/adapter,src)
    with (src/'lib.rs').open('a') as f:
        f.write('\nmod catalog;\n')
    for name in ['version','help','explain']:
        (src/'ops'/f'{name}.rs').write_text(f'pub use crate::catalog::{name} as run;\n')
    (src/'ops/operations.rs').write_text('pub use crate::catalog::{operations as run, row};\n')
    install_fix(oracle,src)
    import runpy
    dev=oracle.parent/'dev/oracle'
    runpy.run_path(str(dev/'install_dev.py'))['install'](dev,src/'ops/dev.rs')
    runpy.run_path(str(dev/'live.py'))['install'](dev,src/'ops/dev/server.rs')
    shutil.copy(oracle.parent/'dev/oracle/adapter/terminal.rs',src/'ops/dev/terminal.rs')
    watch=src/'ops/dev/watch.rs'
    tests=watch.read_text().split('#[cfg(test)]',1)[1]
    watch.write_text((oracle.parent/'dev/oracle/adapter/watch.rs').read_text()+'\n#[cfg(test)]'+tests)
    feedback=oracle.parent/'feedback/oracle'
    sys.path.insert(0,str(feedback))
    try:
        from identity import stage as install_identity
        target=src/"ops/feedback/identity.rs"
        install_identity(feedback,target,target)
        from ledger import stage as install_ledger
        target=src/"ops/feedback/session.rs"
        install_ledger(feedback,target,target)
        from actions import stage as install_actions
        target=src/"ops/feedback/mod.rs"
        install_actions(feedback,target,target)
    finally:
        sys.path.pop(0)
    surface=src/"ops/feedback/surface.rs"
    header=surface.read_text().split('pub fn compute_exact3_surface_summary(')[0]
    surface.write_text(header+(oracle.parent/"feedback/oracle/adapter/surface.rs").read_text())
    shutil.copy(oracle.parent/"feedback/oracle/adapter/redact.rs",src/"ops/feedback/redact.rs")
    admission=oracle.parent/'admission/oracle'
    sys.path.insert(0,str(admission))
    try:
        from install_check import install as install_check
        install_check(admission,src/'ops/check.rs',with_sites=True)
        from install_module import install as install_module
        install_module(admission,src/'ops/module.rs')
    finally:
        sys.path.pop(0)
    release=oracle.parent/'release/oracle'
    shutil.copy(release/'adapter/why.rs',src/'build_why.rs')
    shutil.copy(release/'adapter/update.rs',src/'ops/update.rs')
    sys.path.insert(0,str(release))
    try:
        from setups import install as install_setup
        install_setup(release,src/'ops/release.rs')
        from signing import install as install_sign
        install_sign(release,src/'ops/release.rs')
        from steps import install as install_step
        install_step(release,src/'ops/release.rs')
        from host_packs import install as install_host
        install_host(release,src/'ops/release.rs')
        from builds import install as install_build
        install_build(release,src/'ops/release.rs')
        from android import install as install_android
        install_android(release,src/'ops/release.rs')
        from pushes import install as install_push
        install_push(release,src/'ops/release.rs')
        from symbols import install as install_symbols
        install_symbols(release,src/'ops/release.rs')
        from migrations import install as install_migrate
        install_migrate(release,src/'ops/release.rs')
        from verify import install as install_verify
        install_verify(release,src/'ops/verify.rs')
    finally:
        sys.path.pop(0)
    fmt=src/'ops/fmt.rs'
    original=fmt.read_text()
    fmt.write_text((oracle.parent/'admission/oracle/adapter/fmt.rs').read_text()+'\n'+original[original.index('#[cfg(test)]'):])
    binary=builder(oracle,work)
    # Compare the exact declarations before compiling a consumer.
    # A missing option used to read the document child count.
    catalog=oracle.parent/'catalog/oracle'
    vectors=(catalog/'tables.bin').read_bytes()
    entries=json.loads((catalog/'tables.json').read_text())
    checked=[]
    for name,unix,start,n,m in entries:
        if name not in ('shipping','other'):
            continue
        out=work/('tables-'+name)
        out.mkdir(exist_ok=True)
        env=dict(os.environ,CARGO_MANIFEST_DIR=str(dest/'cli'),OUT_DIR=str(out))
        env.pop('CARGO_CFG_UNIX',None)
        if unix:
            env['CARGO_CFG_UNIX']=''
        subprocess.run([binary],cwd=work,env=env,check=True,stdout=subprocess.DEVNULL)
        assert (dest/'cli/tables/operations.toml').read_bytes()==vectors[start:start+n]
        expected=vectors[start+n:start+n+m]
        assert expected[:4]==bytes(4) and (out/'table.rs').read_bytes()==expected[4:], name
        checked.append((name,m-4))
    assert sorted(name for name,_ in checked)==['other','shipping']
    print('Generated tables match Rust',checked,flush=True)
    (dest/'cli/build.rs').write_text("""fn main() {
    let root=std::path::PathBuf::from(std::env::var_os("XCLI_BUILD").unwrap());
    println!("cargo:rerun-if-env-changed=XCLI_BUILD");
    println!("cargo:rustc-link-search=native={}",root.display());
    println!("cargo:rustc-link-lib=static=manual");
    let status=std::process::Command::new(root.join("compile-table")).status().unwrap();
    if !status.success() { std::process::exit(status.code().unwrap_or(1)); }
}
""")
    for name in ['src/spec.rs', 'src/help.rs', 'src/reference.rs']:
        assert 'crate::bridge' in (dest/'cli'/name).read_text()


def run_suite(dest, package, label, target):
    args = ['cargo', 'test', '--offline', '--locked', '--no-fail-fast', '-p', package]
    if package == 'exact-session-verify':
        args += ['--test', 'cli']
    log = target/'xcli'/f'{label}-{package}.log'
    with log.open('w') as out:
        p = subprocess.run(args, cwd=dest, text=True, stdout=out, stderr=subprocess.STDOUT)
    text = log.read_text()
    counts = re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored', text)
    failures = re.findall(r'^test (.+?) \.\.\. FAILED$', text, re.M)
    result = dict(command=' '.join(args), exit=p.returncode, passed=sum(int(x[0]) for x in counts),
                  failed=sum(int(x[1]) for x in counts), ignored=sum(int(x[2]) for x in counts),
                  failures=sorted(failures))
    if p.returncode:
        result['output'] = [line.strip() for line in text.splitlines() if
                            'candidate failed the ' in line or 'incomplete (hostless):' in line
                            and ('left:' in line or 'right:' in line)
                            or 'called `Option::unwrap()`' in line or 'was still running after' in line]
    print(label, result, flush=True)
    if p.returncode:
        print(text[-1600:])
    return result


def integration(oracle, work, tree):
    # Checks may overlap when a full Rust suite takes longer than one
    # integration interval. Cargo releases its own lock between commands.
    # Protect the binary, copied tree and result logs across all four.
    import fcntl
    gate = Path(os.environ['CARGO_TARGET_DIR'])/'xcli'/'integration.lock'
    gate.parent.mkdir(parents=True,exist_ok=True)
    with gate.open('a') as handle:
        fcntl.flock(handle,fcntl.LOCK_EX)
        return compare_suites(oracle, work, tree)


def compare_suites(oracle, work, tree):
    target = Path(os.environ['CARGO_TARGET_DIR'])
    dest = target/'xcli'/'workspace'
    if dest.exists():
        assert (dest / '.xcli-overlay').is_file(), 'refusing to replace an unrelated directory'
        shutil.rmtree(dest)
    def ignore(folder, names):
        return {'.git','target'} if Path(folder) == tree else set()
    shutil.copytree(tree, dest, symlinks=True, ignore=ignore)
    (dest/'.xcli-overlay').touch()
    refresh_stock(tree,dest)
    # The session derives its Unix socket name from the temporary directory.
    # Keep the test roots short even when the Cargo workspace is nested.
    temp = Path(os.environ.get('XCLI_TEST_TMPDIR',target/'t'))
    temp.mkdir(parents=True,exist_ok=True)
    os.environ.update(TMPDIR=str(temp), EXACT3_FEEDBACK_CONFIG_DIR=str(work/'config'), CARGO_PROFILE_DEV_DEBUG='0',
                      EXACT_SESSION_TEST_PREBUILT='1', RUST_TEST_THREADS='2',
                      EXACT_VERIFY_TEST_BINARY=str(target/'debug'/'exact'))
    os.environ.pop('XCLI_BUILD',None)
    os.environ.pop('EXACT_BLESS', None)
    runs = {}
    for label in ['stock', 'adapter']:
        if label == 'adapter':
            os.environ['XCLI_BUILD']=str(work)
            install(oracle, work, dest)
        runs[label] = {package: run_suite(dest, package, label, target)
                       for package in ('exact-cli', 'exact-session-verify')}
    # The overlay can replace the listed implementations and add module and
    # linkage glue. Check every tracked test and all other original files.
    with (oracle.parent/'GROUPS.tsv').open() as f:
        paths = [p for r in csv.DictReader(f, delimiter='\t') for p in r['paths'].split(',')]
    original=(tree/'cli/src/parse.rs').read_text()
    assert (dest/'cli/src/parse.rs').read_text().endswith(original[original.index('#[cfg(test)]'):])
    runner=(tree/'cli/src/ops/dev.rs').read_text()
    assert (dest/'cli/src/ops/dev.rs').read_text().endswith(runner[runner.index('#[cfg(test)]'):])
    watch=(tree/'cli/src/ops/dev/watch.rs').read_text()
    assert (dest/'cli/src/ops/dev/watch.rs').read_text().endswith(watch[watch.index('#[cfg(test)]'):])
    fmt=(tree/'cli/src/ops/fmt.rs').read_text()
    assert (dest/'cli/src/ops/fmt.rs').read_text().endswith(fmt[fmt.index('#[cfg(test)]'):])
    check=(tree/'cli/src/ops/check.rs').read_text()
    assert (dest/'cli/src/ops/check.rs').read_text().endswith(check[check.index('#[cfg(test)]'):])
    release=(tree/'cli/src/ops/release.rs').read_text()
    assert (dest/'cli/src/ops/release.rs').read_text().endswith(release[release.index('#[cfg(test)]'):])
    verify=(tree/'cli/src/ops/verify.rs').read_text()
    assert (dest/'cli/src/ops/verify.rs').read_text().endswith(verify[verify.index('#[cfg(test)]'):])
    original=(tree/'cli/src/static_web.rs').read_text()
    assert (dest/'cli/src/static_web.rs').read_text().endswith(original[original.index('#[cfg(test)]'):])
    paths.append('session/verify/tests/cli.rs')
    changed = [p for p in paths if (tree/p).read_bytes() != (dest/p).read_bytes()]
    assert sorted(changed) == ['cli/build.rs', 'cli/src/build_why.rs', 'cli/src/dev_preflight.rs',
                               'cli/src/help.rs', 'cli/src/lib.rs', 'cli/src/main.rs',
                               'cli/src/ops/check.rs', 'cli/src/ops/check_admit.rs',
                               'cli/src/ops/check_overlays.rs', 'cli/src/ops/dev.rs',
                               'cli/src/ops/dev/server.rs',
                               'cli/src/ops/dev/terminal.rs',
                               'cli/src/ops/dev/watch.rs',
                               'cli/src/ops/explain.rs', 'cli/src/ops/feedback/identity.rs',
                               'cli/src/ops/feedback/mod.rs', 'cli/src/ops/feedback/redact.rs',
                               'cli/src/ops/feedback/session.rs',
                               'cli/src/ops/feedback/surface.rs',
                               'cli/src/ops/fix.rs', 'cli/src/ops/fix/file.rs',
                               'cli/src/ops/fix/model.rs', 'cli/src/ops/fix/replace.rs', 'cli/src/ops/fmt.rs',
                               'cli/src/ops/help.rs', 'cli/src/ops/mod.rs', 'cli/src/ops/module.rs',
                               'cli/src/ops/operations.rs', 'cli/src/ops/release.rs', 'cli/src/ops/update.rs',
                               'cli/src/ops/verify.rs', 'cli/src/ops/version.rs',
                               'cli/src/parse.rs', 'cli/src/reference.rs', 'cli/src/render.rs', 'cli/src/schema.rs',
                               'cli/src/session.rs', 'cli/src/spec.rs', 'cli/src/static_web.rs', 'cli/src/tui.rs'], changed
    # Compare the exceptions as well as the successful case names.
    for package in runs['stock']:
        def names(label):
            text = (target/'xcli'/f'{label}-{package}.log').read_text()
            return sorted(re.findall(r'^test (.+?) \.\.\. (ok|FAILED|ignored)', text, re.M))
        expected, actual = names('stock'), names('adapter')
        for label, outcomes in [('stock', expected), ('adapter', actual)]:
            r = runs[label][package]
            r['named_cases'] = len(outcomes)
            r['all_cases_named'] = len(outcomes) == r['passed'] + r['failed'] + r['ignored']
        runs['adapter'][package]['same_test_outcomes'] = (expected == actual and all(
            row[package]['all_cases_named'] for row in runs.values()))
    from replayed import compare
    runs['adapter']['exact-cli']['replays'] = compare(tree, target/'xcli')
    return runs


def bindings(oracle, work, src, module="manual"):
    for name in ['pack.rs', 'bridge.rs']:
        shutil.copy(oracle/'adapter'/name, src/name)
    shutil.copy(oracle/'grammar.bin', src)
    shutil.copy(work/'abi'/f'{module}.rs', src/'manual.rs')
    (src/'intern.txt').write_text(''.join(row.split('\t')[2]+'\n'
                                         for row in (oracle/'words.tsv').read_text().splitlines()))

def probe(oracle, work, link, run):
    bindings(oracle, work, work)
    shutil.copy(oracle/'adapter/probe.rs', work)
    shutil.copy(oracle/'adapter/generated.rs', work)
    text = (work/'bridge.rs').read_text()
    skip = {'word':'""','usage':'String::new()','writes':'false','verb':'String::new()',
            'top':'String::new()','parser_refusals':'Vec::new()','total_bytes':'0','page':'String::new()'}
    for name, result in skip.items():
        a = text.index('{', text.index('pub fn '+name+'('))
        b = text.index('\n}', a)
        text = text[:a+1] + '\n    '+result+text[b:]
    (work/'skipped.rs').write_text(text)
    link(work/'probe.rs', 'probe', '-L', '.', '-lstatic=manual')
    count = int(run(work/'probe'))
    shutil.copyfile(work/'generated.json', oracle/'generated.json')
    return count
