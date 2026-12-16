"""Check the shared K modules: fresh, verified and tested on both targets.

1. publish.py --check: records.lsrk and rows.lsrk match their sources.
2. Lean verification of rows.lsrk and of its consumer on native64 and wasm32.
3. rows_test.lsrk, a separate module importing both files, on the three
   native arms and as a wasm32 module run by node.
4. tables_test.lsrk (60 tables) on the three native arms and on wasm32.
5. R9: every public function of rows.lsrk, skipped by an early return of
   each constant answer its type allows, must fail the native tests or
   the wasm32 run. Every public function of tables.lsrk, skipped the same
   way, must fail its table's test, run alone in an importing module on
   the three native arms. A trap counts as a refusal (R12).
   SHARED_SKIPS=sample (the combined check) skips every tenth table's
   functions; the default skips all 60 tables.
6. plan.lsrk, builder.lsrk and values.lsrk: Lean verification on both
   targets, then their test modules on the three native arms and on
   wasm32. The Rust oracles oracle/plan_fixture.rs, builder_fixture.rs
   and value_fixture.rs (linked
   against the release exact-plan built from RUST_TREE) print the tests;
   publish.importing adds their import lines. plan_test opens Rust's
   encoded plan, makes contract/cli's edits and must reproduce Rust's
   strings, validation answers and bytes. builder_test assembles a body
   through every Asm method and builds a plan through the builder, with
   Rust's IDs, code ranges and saved bytes; it also runs the builder
   group's scenario (against Rust's scenario.rs bytes) and finish tests.
   values_test builds twelve sample values and must give Rust's bytes,
   Debug, JSON, readers and equality; retain and release must move strong
   counts as Rust's clone and drop do; refusals match Rust's.
   R9: every public function of either module, skipped by each constant
   answer, must fail the wasm32 run (the same tests, much faster than
   three arms). A skip whose answer is the function's whole body (a
   constructor returning that constant) is reported as equivalent, not
   refused. A skipped module that does not build fails the check.
   SHARED_SKIPS=sample skips every tenth builder function.
Run after sourcing oracle/setup.sh (RUST_TREE, CARGO_TARGET_DIR, PLAN_RUSTC).
Prints one JSON object; exits nonzero on any failure.
"""
from pathlib import Path
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
import publish

here = Path(__file__).resolve().parent
laser = os.environ['LASER']
storage = here.parent/'oracle/storage.js'
EMPTY_TABLE = 'PlanTable(first: 0, rows: 0, width: 0, lent: false, source: PlanBytes(offset: 0, len: 0), wire_size: 0)'


def run(*args, cwd):
    p = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    return p.returncode, p.stdout


def zero(name, types):
    """A literal of record name with every field zero or false."""
    names = set(re.findall(r'(?m)^record (\w+):', types))
    parts = []
    for key, ty in publish.fields(types, name):
        parts.append(f'{key}: ' + (zero(ty, types) if ty in names else 'false' if ty == 'bool' else '0'))
    return name + '(' + ', '.join(parts) + ')'


def skips(text, types=None):
    """(function, answer, offset) for each early return a skipped call could give."""
    out = []
    # After the facets line and any certify clauses, which must precede statements.
    for m in re.finditer(r'(?m)^pub fn (\w+)\(.*\) -> (\w+):\n\tfacets [^\n]*\n(?:\tcertify [^\n]*\n)*', text):
        name, kind = m[1], m[2]
        answers = {'bool': ['true', 'false'], 'u32': ['0', 'PLAN_NONE'], 'u64': ['0'], 'u8': ['0'], 'i32': ['0'],
                   'f64': ['0.0'],
                   'PlanTable': [EMPTY_TABLE], 'PlanRowsIter': ['PlanRowsIter(front: 0, back: 0)']}.get(kind)
        if answers is None:
            answers = [zero(kind, types)]
        out += [(name, answer, m.end()) for answer in answers]
    return out


def suite(work):
    """Native three-arm tests and the wasm32 run; returns (passed, wasm, log)."""
    code, log = run(laser, 'test', 'rows_test.lsrk', '--target=native64', '--pilot-fuel', '200000000', '--json', cwd=work)
    passed = json.loads(log[log.index('{'):])['passed'] if code == 0 else 0
    code, wlog = run(laser, 'build', 'rows_test.lsrk', '--target=wasm32', '--release', '--lean', '-o', 'rows_test.wasm', cwd=work)
    if code == 0:
        code, wlog = run('node', str(storage), 'rows_test.wasm', 'shared_rows', cwd=work)
    wasm = int(re.search(r'matched (\d+)', wlog)[1]) if code == 0 else 0
    return passed, wasm, log + wlog


# Each generated module and the number of tests its oracle prints.
API_TESTS = (('plan', 57), ('builder', 5), ('values', 15), ('stdlib', 2))


def oracle(work, name, release, deps, source):
    """Compile a Rust oracle against the release exact-plan; returns its path."""
    subprocess.run([os.environ['PLAN_RUSTC'], '--edition=2021', '-O', '-Cpanic=abort', str(source),
                    '--extern', 'exact_plan='+str(release/'libexact_plan.rlib'), *deps, '-o', str(work/name)],
                   check=True)
    return work/name


def fixtures(work):
    """Write each API module's test (API_TESTS) into work from the Rust oracles."""
    subprocess.run(['cargo', 'build', '--release', '--offline', '--locked', '-p', 'exact-plan'],
                   cwd=os.environ['RUST_TREE'], check=True, stdout=subprocess.DEVNULL)
    release = Path(os.environ['CARGO_TARGET_DIR'])/'release'
    deps = sorted({'-Ldependency='+str(p.parent) for p in release.rglob('*.rlib')})
    def body(name):
        exe = oracle(work, name, release, deps, here/'oracle'/(name+'.rs'))
        return subprocess.run([str(exe)], cwd=work, stdout=subprocess.PIPE, text=True, check=True).stdout
    def write(name, text, modules):
        mods = {m: (here/m).read_text() for m in modules}
        (work/name).write_text(publish.importing(text, mods) + text)
    collection = (body('collection_fixture') + '\n' + body('code_fixture') + '\n' + body('package_fixture') + '\n'
                  + (here/'oracle'/'collection.lsrk').read_text())
    write('plan_test.lsrk', body('plan_fixture') + '\n' + collection, ('records.lsrk', 'tables.lsrk', 'plan.lsrk'))
    scenario = here.parent/'builder/oracle'
    subprocess.run([str(oracle(work, 'scenario', release, deps, scenario/'scenario.rs'))], cwd=work, check=True)
    data = 'b"' + ''.join(f'\\x{b:02x}' for b in (work/'scenario.bin').read_bytes()) + '"'
    text = (body('builder_fixture') + '\nconst PLAN_SCENARIO: Slice[u8]=' + data + '\n\n'
            + (scenario/'scenario.lsrk').read_text() + '\n' + (scenario/'finish.lsrk').read_text())
    write('builder_test.lsrk', text, ('records.lsrk', 'tables.lsrk', 'builder.lsrk'))
    write('values_test.lsrk', body('value_fixture'), ('records.lsrk', 'values.lsrk'))
    write('stdlib_test.lsrk', body('stdlib_fixture'), ('records.lsrk', 'stdlib.lsrk'))


def wasm_run(work, module):
    """module's tests built for wasm32 and run by node; (passed, log).
    passed is None when the module does not build."""
    code, log = run(laser, 'build', module+'.lsrk', '--target=wasm32', '--release', '--lean', '-o', module+'.wasm', cwd=work)
    if code != 0:
        return None, log
    code, log = run('node', str(storage), module+'.wasm', module, cwd=work)
    return (int(re.search(r'matched (\d+)', log)[1]) if code == 0 else 0), log


def module_suite(work, module):
    """A test module on the three native arms and on wasm32."""
    code, log = run(laser, 'test', module+'.lsrk', '--target=native64', '--pilot-fuel', '200000000', '--json', cwd=work)
    passed = json.loads(log[log.index('{'):])['passed'] if code == 0 else 0
    wasm, wlog = wasm_run(work, module)
    return passed, wasm, log + wlog


def equivalent(text, at, answer):
    """The function body at at is only `return answer`."""
    rest = text[at:].split('\n\n', 1)[0].strip('\n').split('\n')
    return [line.strip() for line in rest if not line.strip().startswith('certify')] == ['return ' + answer]


def module_skips(work, name, test, expected, types, sample):
    """R9 skips of name's public functions against test's wasm32 run."""
    text = (here/name).read_text()
    chosen = skips(text, types)
    if sample:
        keep = set(sorted({n for n, _, _ in chosen})[::10])
        chosen = [c for c in chosen if c[0] in keep]
    out = {'functions': len({n for n, _, _ in chosen}), 'refused': 0, 'survivors': [], 'equivalent': [], 'unbuilt': []}
    for fn, answer, at in chosen:
        if equivalent(text, at, answer):
            out['equivalent'].append(fn+' -> '+answer)
            continue
        (work/name).write_text(text[:at]+'\tif true: return '+answer+'\n'+text[at:])
        passed, _ = wasm_run(work, test)
        if passed is None:
            out['unbuilt'].append(fn+' -> '+answer)
        elif passed == expected:
            out['survivors'].append(fn+' -> '+answer)
        else:
            out['refused'] += 1
    (work/name).write_text(text)
    return out


def main():
    subprocess.run([sys.executable, str(here/'publish.py'), '--check'], check=True)
    result = {}
    base = Path(os.environ.get('TMPDIR', here))
    with tempfile.TemporaryDirectory(prefix='plan-shared.', dir=base) as tmp:
        work = Path(tmp)
        for name in ('records.lsrk', 'rows.lsrk', 'rows_test.lsrk'):
            shutil.copy(here/name, work)
        for name in ('tables.lsrk', 'tables_test.lsrk', 'plan.lsrk', 'builder.lsrk', 'values.lsrk', 'stdlib.lsrk'):
            shutil.copy(here/name, work)
        for module in ('rows', 'rows_test', 'tables', 'tables_test', 'plan', 'builder', 'values', 'stdlib'):
            for target in ('native64', 'wasm32'):
                code, log = run(laser, 'verify', module+'.lsrk', '--target='+target, '--lean', '--json', cwd=work)
                assert code == 0, log[-2000:]
                v = json.loads(log[log.index('{'):])
                assert v['ok'] and v['verification_mode'] == 'lean4' and v['lean_certify_ok'], log[-2000:]
                result['lean_'+module+'_'+target] = {'approved': v['lean_approved_sites'], 'sites': v['lean_total_sites'],
                                                     'residual': len(v['lean_residuals'])}
        passed, wasm, log = suite(work)
        assert passed == 5 and wasm == 5, (passed, wasm, log[-3000:])
        result['tests'] = {'native_three_arm': passed, 'wasm32': wasm}
        text = (here/'rows.lsrk').read_text()
        survivors, refused = [], 0
        for name, answer, at in skips(text):
            (work/'rows.lsrk').write_text(text[:at]+'\tif true: return '+answer+'\n'+text[at:])
            passed, wasm, _ = suite(work)
            if passed == 5 and wasm == 5:
                survivors.append(name+' -> '+answer)
            else:
                refused += 1
        (work/'rows.lsrk').write_text(text)
        result['skips'] = {'refused': refused, 'survivors': survivors}
        code, log = run(laser, 'test', 'tables_test.lsrk', '--target=native64', '--pilot-fuel', '200000000', '--json', cwd=work)
        native = json.loads(log[log.index('{'):])['passed'] if code == 0 else 0
        code, wlog = run(laser, 'build', 'tables_test.lsrk', '--target=wasm32', '--release', '--lean', '-o', 'tables_test.wasm', cwd=work)
        if code == 0:
            code, wlog = run('node', str(storage), 'tables_test.wasm', 'shared_tables', cwd=work)
        wasm = int(re.search(r'matched (\d+)', wlog)[1]) if code == 0 else 0
        parts = publish.table_tests()
        assert native == wasm == len(parts) == 60, (native, wasm, log[-2000:], wlog[-2000:])
        result['tables'] = {'native_three_arm': native, 'wasm32': wasm}
        # types.lsrk, then the group records records.lsrk publishes, for zero().
        types = (here.parent/'types.lsrk').read_text() + '\n' + (here/'records.lsrk').read_text().replace('pub record ', 'record ')
        tables = (here/'tables.lsrk').read_text()
        sample = os.environ.get('SHARED_SKIPS') == 'sample'
        chosen = [part for i, part in enumerate(parts) if not sample or i % 10 == 0]
        table_survivors, table_refused = [], 0
        for part in chosen:
            (work/'one_test.lsrk').write_text(publish.test_module([part]))
            for name, answer, at in skips(tables, types):
                if name not in part[2]:
                    continue
                (work/'tables.lsrk').write_text(tables[:at]+'\tif true: return '+answer+'\n'+tables[at:])
                code, log = run(laser, 'test', 'one_test.lsrk', '--target=native64', '--pilot-fuel', '200000000', '--json', cwd=work)
                if code == 0 and json.loads(log[log.index('{'):])['passed'] == 1:
                    table_survivors.append(name+' -> '+answer)
                else:
                    table_refused += 1
        (work/'tables.lsrk').write_text(tables)
        result['table_skips'] = {'tables': len(chosen), 'refused': table_refused, 'survivors': table_survivors}
        fixtures(work)
        for module, expected in API_TESTS:
            passed, wasm, log = module_suite(work, module+'_test')
            assert passed == expected and wasm == expected, (module, passed, wasm, log[-3000:])
            result[module] = {'native_three_arm': passed, 'wasm32': wasm}
        for module, expected in API_TESTS:
            result[module+'_skips'] = module_skips(work, module+'.lsrk', module+'_test', expected, types,
                                                   sample and module == 'builder')
    print(json.dumps(result), flush=True)
    assert not table_survivors, table_survivors
    for key in [m+'_skips' for m, _ in API_TESTS]:
        assert not result[key]['survivors'] and not result[key]['unbuilt'], result[key]
    assert not survivors, survivors


if __name__ == '__main__':
    main()
