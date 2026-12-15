"""Run the same Rust callers with each columns entry disconnected in turn."""
from pathlib import Path
import os
import re
import shutil


def bypass(run, s, rust, opts):
    src = s/'disconnect'
    shutil.copytree('oracle/adapter', src, dirs_exist_ok=True)
    lib = src/'lib.rs'
    code = lib.read_text()
    driver = s/'entry.rs'
    tests = rust/'layout/columns/tests'
    calls = s/'dispatch.rs'
    calls.write_text((tests/'dispatch.rs').read_text()+'\n'+Path('oracle/cancel.rs').read_text())
    body = f'''#[path="{calls}"] mod dispatch;
#[path="{tests/'intrinsic.rs'}"] mod intrinsic;
#[test]
fn fitted() {{
    use exact_layout::*;
    let space = ConstraintSpace::root([Available::Definite(LayoutUnit::ZERO); 2], EnvRevision(0));
    let key = NodeKey {{ index: 0, generation: 1 }};
    assert!(exact_layout_columns::fitted_button(key, &QuestionKind::Layout(space)).is_ok());
}}
'''
    changed = {}
    for entry in ['stock', 'linked', 'register_columns', 'columns_factory', 'fitted_button', 'Probe', 'Bridge', 'Drop']:
        edited = entry not in ('stock', 'linked')
        if edited:
            if entry == 'Drop':
                start = code.index('fn drop(')
                end = '\n    }'
                replacement = ''
            elif entry in ('Probe', 'Bridge'):
                start = code.index('fn step(', code.index('impl SolverFrame for '+entry))
                end = '\n    }'
                replacement = 'FrameStep::Refuse(LayoutRefusal::UnsupportedSpace)'
            else:
                start = code.index('pub fn '+entry+'(')
                end = '\n}'
                replacement = '' if entry == 'register_columns' else 'Err(LayoutRefusal::UnsupportedSpace)'
            pos = code.index('{', start)+1
            lib.write_text(code[:pos]+replacement+code[code.index(end, pos):])
        prefix = '' if entry == 'stock' else (
            'extern crate self as exact_layout_columns;\n'
            f'#[path="{lib}"] mod bridge; pub use bridge::*;\n')
        driver.write_text(prefix+body)
        link = [] if entry == 'stock' else ['-Lnative='+str(s), '-lstatic=columns']
        exe = s/('entry_'+entry)
        run(3, 'rustc', '--test', *opts, driver, *link, '-o', exe, cwd=rust,
            env=dict(os.environ, COLUMNS_BINDINGS=str(s/'columns.rs')))
        output = run(3, exe, '--test-threads=1', fail=edited)
        passed = set(re.findall(r'^test (\S+) \.\.\. ok$', output, re.M))
        failed = set(re.findall(r'^test (\S+) \.\.\. FAILED$', output, re.M))
        if entry == 'stock':
            expected = passed
            assert 'fitted' in expected
        else:
            assert passed | failed == expected, output
        if edited:
            assert failed, output
            changed[entry] = sorted(failed)
    return dict(cases=len(expected), failed_by_bypass=changed)
