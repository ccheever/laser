"""Run the stock suites and a release-only runtime replacement on identical tests."""
import os
from pathlib import Path
import re
import shutil
import sys

sys.path.insert(0, 'oracle')
from integration import refresh_stock, run_suite


def install(oracle, work, dest):
    import setups, signing, steps, host_packs, builds, android, pushes, symbols, migrations, verify
    src = dest / 'cli/src'
    for name in ('build_why', 'ops/update'):
        shutil.copy(oracle / 'adapter' / ('why.rs' if name == 'build_why' else 'update.rs'),
                    src / (name + '.rs'))
    verify.install(oracle, src / 'ops/verify.rs')
    for module in (setups, signing, steps, host_packs, builds, android, pushes, symbols, migrations):
        module.install(oracle, src / 'ops/release.rs')
    import presentations
    presentations.install(oracle,src/'ops/release.rs')
    for name in ('build_why', 'ops/update', 'ops/verify', 'ops/release'):
        path = src / (name + '.rs')
        path.write_text(path.read_text().replace('parse::Reader', 'bridge::Reader'))
    with (src / 'lib.rs').open('a') as output:
        output.write('\nmod bridge;\n')
    parser = Path('parse/oracle/adapter/parse.rs').read_text()
    reader = parser[parser.index('pub(crate) struct Reader'):parser.index('    fn fix(')] + '}\n'
    (src / 'bridge.rs').write_text('pub(crate) mod library { include!("manual.rs"); }\n' + reader)
    shutil.copy(work / 'abi/manual.rs', src)
    script = dest / 'cli/build.rs'
    head = """fn main() {
    println!("cargo:rerun-if-env-changed=XCLI_BUILD");
    println!("cargo:rustc-link-search=native={}", std::env::var("XCLI_BUILD").unwrap());
    println!("cargo:rustc-link-lib=static=manual");"""
    script.write_text(script.read_text().replace('fn main() {', head))
    os.environ['XCLI_BUILD'] = str(work)


def compare(tree, work, oracle, stock_only=False):
    target = Path(os.environ['CARGO_TARGET_DIR'])
    root = target / 'xcli'
    root.mkdir(exist_ok=True)
    dest = root / 'release-workspace'
    marker = dest / '.release-overlay'
    if dest.exists():
        assert marker.is_file()
        shutil.rmtree(dest)
    shutil.copytree(tree, dest, symlinks=True,
                    ignore=lambda folder, names: {'.git', 'target'} if Path(folder) == tree else set())
    marker.touch()
    refresh_stock(tree, dest)
    tmp = Path(os.environ.get('XCLI_TEST_TMPDIR', target.parent / 't'))
    tmp.mkdir(exist_ok=True, parents=True)
    os.environ.update(TMPDIR=str(tmp), EXACT3_FEEDBACK_CONFIG_DIR=str(work / 'config'),
                      CARGO_PROFILE_DEV_DEBUG='0', EXACT_SESSION_TEST_PREBUILT='1',
                      RUST_TEST_THREADS='2', EXACT_VERIFY_TEST_BINARY=str(target / 'debug/exact'))
    os.environ.pop('EXACT_BLESS', None)
    os.environ.pop('XCLI_BUILD', None)
    result = {}
    for label in ('stock', 'adapter'):
        if label == 'adapter':
            install(oracle, work, dest)
            for path in list((tree / 'cli/tests').rglob('*.rs')) + [
                    tree / 'cli/src/ops/release/tests.rs', tree / 'session/verify/tests/cli.rs']:
                assert path.read_bytes() == (dest / path.relative_to(tree)).read_bytes()
            for path in ('cli/src/ops/verify.rs', 'cli/src/ops/release.rs'):
                assert (dest / path).read_text().endswith((tree / path).read_text().split('#[cfg(test)]')[-1])
        result[label] = {}
        for package in ('exact-cli', 'exact-session-verify'):
            prefix = 'release-' + label
            row = run_suite(dest, package, prefix, target)
            log = (root / f'{prefix}-{package}.log').read_text()
            cases = sorted(re.findall(r'^test (.+?) \.\.\. (ok|FAILED|ignored)', log, re.M))
            assert cases and len(cases) == row['passed'] + row['failed'] + row['ignored'], row
            assert row['failed'] == len(row['failures']) and bool(row['exit']) == bool(row['failed']), row
            row['cases'] = cases
            result[label][package] = row
            if label == 'adapter':
                assert cases == result['stock'][package]['cases'], package
        if stock_only:
            break
    return result


if __name__ == '__main__':
    compare(Path(os.environ['RUST_TREE']), Path(os.environ['TMPDIR']), Path('release/oracle'), True)
