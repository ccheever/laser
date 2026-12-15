"""Put only the runtime adapter and generated ABI into an isolated Cargo tree."""
import os
import re
import shutil
from pathlib import Path
import subprocess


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
    for name in ['pack.rs', 'bridge.rs']:
        shutil.copy(oracle/'adapter'/name, src/name)
    shutil.copy(oracle/'grammar.bin', src)
    shutil.copy(work/'abi/manual.rs', src)
    (src/'intern.txt').write_text(''.join(row.split('\t')[2]+'\n'
                                         for row in (oracle/'words.tsv').read_text().splitlines()))
    build = dest/'cli/build.rs'
    cargo = """fn main() {
    println!("cargo:rustc-link-search=native={}", std::env::var("XCLI_BUILD").unwrap());
    println!("cargo:rustc-link-lib=static=manual");
"""
    build.write_text(build.read_text().replace('fn main() {', cargo))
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
                  failures=failures)
    print(label, result, flush=True)
    if p.returncode:
        print(text[-1600:])
    return result


def integration(oracle, work, tree):
    target = Path(os.environ['CARGO_TARGET_DIR'])
    dest = target/'xcli'/'workspace'
    if dest.exists():
        shutil.rmtree(dest)
    shutil.copytree(tree, dest, symlinks=True, ignore=shutil.ignore_patterns('.git', 'target'))
    os.environ.update(EXACT3_FEEDBACK_CONFIG_DIR=str(work/'config'), CARGO_PROFILE_DEV_DEBUG='0',
                      EXACT_SESSION_TEST_PREBUILT='1', RUST_TEST_THREADS='2',
                      EXACT_VERIFY_TEST_BINARY=str(target/'debug'/'exact'), XCLI_BUILD=str(work))
    os.environ.pop('EXACT_BLESS', None)
    runs = {}
    for label in ['stock', 'adapter']:
        if label == 'adapter':
            install(oracle, work, dest)
        runs[label] = {package: run_suite(dest, package, label, target)
                       for package in ('exact-cli', 'exact-session-verify')}
    return runs
