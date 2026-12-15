"""Install bindings only in a scratch copy. Never edit the Exact3 reference."""
import os
from pathlib import Path
import re
import shutil
import subprocess


def overlay(c):
    root = c.scratch / 'integrated'
    if root.exists():
        shutil.rmtree(root)
    shutil.copytree(c.rust, root, symlinks=True, ignore=shutil.ignore_patterns('.git', 'target'))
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
    (bindings / 'lib.rs').write_text('include!("paint.rs");\n')
    shutil.copy(c.abi / 'paint.rs', bindings / 'paint.rs')
    (bindings / 'build.rs').write_text(f"""
fn main() {{
    println!("cargo:rustc-link-search=native={{}}", env!("CE_ABI"));
    println!("cargo:rustc-link-lib=static=paint");
    println!("cargo:rustc-link-lib=static=sides");
}}
""")
    os.environ['CE_ABI'] = str(c.abi)
    os.environ['CE_SIDES_RS'] = str(c.abi / 'sides.rs')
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
    return root


def integrated(c):
    root = overlay(c)
    results = dict(commands=[], packages={}, passed=False)
    c.report['rungs'][3] = results
    for package in ('exact-engine-worker', 'exact-core-engine'):
        args = ['cargo', 'test', '--offline', '--locked', '-p', package]
        results['commands'].append(' '.join(args))
        log = c.scratch / f'{package}.log'
        print(' '.join(args), flush=True)
        with log.open('w') as stream:
            run = subprocess.run(args, cwd=root, stdout=stream, stderr=subprocess.STDOUT)
        output = log.read_text()
        if run.returncode and package == 'exact-core-engine':
            marker = 'error[E0063]: missing field `clipboard` in initializer of `Links`'
            assert marker in output and 'core-link/tests/fixtures/body.expr:1:1' in output, output[-2000:]
            stock_args = args + ['--test', 'contract']
            stock = subprocess.run(stock_args, cwd=c.rust, capture_output=True, text=True)
            assert stock.returncode and marker in stock.stderr
            results['commands'].append('stock ' + ' '.join(stock_args))
            results['blocked'] = output[output.index(marker):].split('For more information')[0].strip()
            print(results['blocked'], flush=True)
            # Exercise all test bodies with the repository generator's output
            # as a separate diagnostic. This does not qualify as rung three.
            examples = root / 'engine/core-engine/examples'
            examples.mkdir(exist_ok=True)
            shutil.copy('oracle/regen.rs', examples / 'ce_regen.rs')
            regen = ['cargo', 'run', '--offline', '--locked', '-p', package, '--example', 'ce_regen']
            results['commands'].append(' '.join(regen))
            regen_run = subprocess.run(regen, cwd=root, capture_output=True, text=True)
            assert regen_run.returncode == 0, regen_run.stderr[-2000:]
            fixture = root / 'engine/core-link/tests/fixtures/body.expr'
            assert 'clipboard:' in regen_run.stdout
            fixture.write_text(regen_run.stdout)
            (examples / 'ce_regen.rs').unlink()
            results['commands'].append('regenerated external fixture only, ' + ' '.join(args))
            package += ' (regenerated external fixture)'
            log = c.scratch / 'diagnostic.log'
            with log.open('w') as stream:
                run = subprocess.run(args, cwd=root, stdout=stream, stderr=subprocess.STDOUT)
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
