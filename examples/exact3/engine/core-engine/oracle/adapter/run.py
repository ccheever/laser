"""Install bindings only in a scratch copy. Never edit the Exact3 reference."""
import hashlib
import os
import fcntl
from pathlib import Path
import re
import shutil
import subprocess
from . import engine


def overlay(c):
    root = c.scratch / 'integrated'
    if root.exists():
        lake = root / "semantics/.lake"
        if lake.is_dir():
            saved = c.scratch / "lake-cache"
            if saved.exists():
                shutil.rmtree(saved)
            lake.rename(saved)
        shutil.rmtree(root)
    shutil.copytree(c.rust, root, symlinks=True, ignore=shutil.ignore_patterns('.git', 'target', '.lake'))
    if (c.scratch / "lake-cache").exists():
        (c.scratch / "lake-cache").rename(root / "semantics/.lake")
    # A previous diagnostic may have built the regenerated expression.
    # copytree preserves timestamps and Cargo shares a cache across runs.
    (root / 'engine/core-link/tests/fixtures/body.expr').touch()
    package = root / 'engine/core-engine'
    bindings = package / 'ce-bindings'
    bindings.mkdir()
    (bindings / 'Cargo.toml').write_text("""[package]
name = "ce-bindings"
version = "0.1.0"
edition = "2021"
[lib]
path = "lib.rs"
""")
    # Keep generated unsafe ABI in its own crate. The engine forbids unsafe code.
    shutil.copy(c.abi / 'combined.rs', bindings / 'lib.rs')
    (bindings / 'build.rs').write_text(f"""
fn main() {{
    println!("cargo:rerun-if-changed={{}}/libcombined.a", env!("CE_ABI"));
    println!("cargo:rustc-link-search=native={{}}", env!("CE_ABI"));
    println!("cargo:rustc-link-lib=static=combined");
}}
""")
    os.environ['CE_ABI'] = str(c.abi)
    os.environ['CE_SIDES_RS'] = str(c.abi / 'combined.rs')
    dep = '\nce-bindings = { path = "ce-bindings" }'
    manifest = package / 'Cargo.toml'
    text = manifest.read_text()
    for key in ['[dependencies]', '[build-dependencies]']:
        text = text.replace(key, key + dep)
    manifest.write_text(text)
    lock = root / 'Cargo.lock'
    text = lock.read_text()
    start = text.index('dependencies = [', text.index('name = "exact-core-engine"')) + len('dependencies = [')
    lock.write_text(text[:start] + '\n "ce-bindings",' + text[start:] +
                    '\n[[package]]\nname = "ce-bindings"\nversion = "0.1.0"\n')
    # Link the generated bindings into the build executable via the build dependency.
    body = Path("oracle/adapter/build.rs").read_text()
    (package / 'build.rs').write_text('extern crate ce_bindings;\n' + body)
    border = package / 'src/border.rs'
    code = border.read_text()
    a = code.index('#[derive(Clone, Copy)]')
    b = code.index("#[cfg(test)]\nmod tests")
    shutil.copy("oracle/adapter/row.rs", package / "src/ce_row.rs")
    code = code[:a] + Path('oracle/adapter/border.rs').read_text() + code[b:]
    border.write_text(code)
    for name, dst in [("stacking", "stacking"), ("facts","ce_facts"), ("absent","stacking_absent")]:
        shutil.copy(f"oracle/adapter/{name}.rs", package / f"src/{dst}.rs")
    engine.install(package)
    from . import groups
    c.report["adapter_groups"] = ["paint", "engine"] + groups.install(package)
    return root


def integrated(c):
    # Each named check has its own patched tree and archives. Keep just
    # one Cargo cache for these overlays and hold the lock across commands.
    target = c.target / "core-engine" / "adapter-target"
    target.mkdir(parents=True, exist_ok=True)
    with (target / 'overlay.lock').open('a') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        return run_integrated(c, target)


def run_integrated(c, target):
    root = overlay(c)
    results = dict(commands=[], packages={}, passed=False)
    c.report['rungs'][3] = results
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), LEAN_NUM_THREADS="2",
               RUST_TEST_THREADS="2")
    # Compare the public engine trace again with the joined native library.
    examples = root / 'engine/core-engine/examples'
    examples.mkdir(exist_ok=True)
    probe = examples / 'ce_capture.rs'
    trace = Path('engine/oracle/capture.rs').read_text()
    if 'drawing' in c.report['adapter_groups']:
        # Rust normally compiles this resource owner only with canvas-draw.
        # Test its actual imports and session alongside projection's ledger.
        trace = '#[path = "../src/draw_resources.rs"] mod draw_resources;\n' + trace
        marker = '    let plan = contract::compile(source).unwrap();'
        assert marker in trace
        trace = trace.replace(marker, marker + '''
    let mut resources = draw_resources::Resources::new(&plan, &[]);
    assert!(resources.drain().is_empty());''', 1)
    probe.write_text(trace)
    args = ['cargo', 'run', '--offline', '--locked', '-p', 'exact-core-engine', '--example', 'ce_capture']
    results['commands'].append(' '.join(args))
    capture = subprocess.run(args, cwd=root, env=env, capture_output=True, text=True)
    probe.unlink()
    (c.scratch / "capture.log").write_text(capture.stderr)
    assert capture.returncode == 0, capture.stderr[-2500:]
    assert capture.stdout == Path('engine/oracle/cases.jsonl').read_text(), capture.stdout[-1200:]
    results['engine_trace_rows'] = len(capture.stdout.splitlines())
    results['drawing_resource_probe'] = 'drawing' in c.report['adapter_groups']
    print("Joined engine trace", results['engine_trace_rows'], flush=True)
    for package in ('exact-engine-worker', 'exact-core-engine'):
        args = ['cargo', 'test', '--offline', '--locked', '-p', package]
        results['commands'].append(' '.join(args))
        log = c.scratch / f'{package}.log'
        print(' '.join(args), flush=True)
        with log.open('w') as stream:
            run = subprocess.run(args, cwd=root, env=env, stdout=stream, stderr=subprocess.STDOUT)
        output = log.read_text()
        if run.returncode and package == 'exact-core-engine':
            marker = 'error[E0063]: missing field `clipboard` in initializer of `Links`'
            assert marker in output and 'core-link/tests/fixtures/body.expr:1:1' in output, output[-2000:]
            stock_args = args + ['--test', 'contract']
            stock_env = dict(os.environ, CARGO_TARGET_DIR=str(c.target / 'core-engine' / 'stock'))
            stock = subprocess.run(stock_args, cwd=c.rust, capture_output=True, text=True, env=stock_env)
            assert stock.returncode and marker in stock.stderr
            results['commands'].append('stock CARGO_TARGET_DIR=$CARGO_TARGET_DIR/core-engine/stock ' + ' '.join(stock_args))
            assert re.findall(r'error\[E[0-9]+\]', output) == ['error[E0063]']
            assert 'core-link/tests/fixtures/body.expr:1:1' in stock.stderr
            results['stock_exit'] = stock.returncode
            results['engine_exit'] = run.returncode
            results['blocked'] = output[output.index(marker):].split('For more information')[0].strip()
            print(results['blocked'], flush=True)
            lib = args + ['--lib']
            results['commands'].append(' '.join(lib))
            unit = subprocess.run(lib, cwd=root, env=env, stdout=subprocess.PIPE,
                                  stderr=subprocess.STDOUT, text=True)
            (c.scratch / 'unit.log').write_text(unit.stdout)
            assert unit.returncode == 0, unit.stdout[-2000:]
            tested, skipped = re.search(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored', unit.stdout).groups()
            results['packages'][package + ' --lib'] = dict(passed=int(tested), ignored=int(skipped))
            from . import roster
            results['commands'].append('stock ' + ' '.join(lib) + ' -- --list')
            results['library_roster'] = roster.check(c, lib, stock_env, unit.stdout)
            print('library roster', results['library_roster'], flush=True)
            # Exercise all test bodies with the repository generator's output
            # as a separate diagnostic. This does not qualify as rung three.
            examples = root / 'engine/core-engine/examples'
            examples.mkdir(exist_ok=True)
            shutil.copy('oracle/regen.rs', examples / 'ce_regen.rs')
            regen = ['cargo', 'run', '--offline', '--locked', '-p', package, '--example', 'ce_regen']
            results['commands'].append(' '.join(regen))
            regen_run = subprocess.run(regen, cwd=root, env=env, capture_output=True, text=True)
            assert regen_run.returncode == 0, regen_run.stderr[-2000:]
            fixture = root / 'engine/core-link/tests/fixtures/body.expr'
            added = b'    clipboard: None,\n'
            before = fixture.read_bytes()
            after = regen_run.stdout.encode()
            assert before == (c.rust / fixture.relative_to(root)).read_bytes()
            assert after.count(added) == 1 and after.replace(added, b'') == before
            results['diagnostic_fixture'] = dict(stock=hashlib.sha256(before).hexdigest(),
                                                  generated=hashlib.sha256(after).hexdigest(),
                                                  added=added.decode())
            fixture.write_bytes(after)
            (examples / 'ce_regen.rs').unlink()
            results['commands'].append('regenerated external fixture only, ' + ' '.join(args))
            package += ' (regenerated external fixture)'
            log = c.scratch / 'diagnostic.log'
            with log.open('w') as stream:
                run = subprocess.run(args, cwd=root, env=env, stdout=stream, stderr=subprocess.STDOUT)
            output = log.read_text()
        counts = re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored', output)
        results['packages'][package] = dict(passed=sum(int(a) for a,b in counts),
                                            ignored=sum(int(b) for a,b in counts))
        if run.returncode or not counts:
            print(output[-3000:])
            raise RuntimeError(f'{package} tests failed')
        assert results['packages'][package]['passed'] > 0
        print(results['packages'][package], flush=True)
    results["passed"] = "blocked" not in results
