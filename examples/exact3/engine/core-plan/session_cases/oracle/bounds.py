"""Compare refusal precedence and retry with the pinned Rust APIs."""
import json
from pathlib import Path
import shutil


def harvest(run, rust, work, flags):
    src = (rust/'engine/core-plan/tests/events.rs').read_text()
    (work/'event.contract').write_text(src.split('let source = r#"', 1)[1].split('"#;', 1)[0])
    shutil.copyfile(Path(__file__).with_suffix('.rs'), work/'bounds.rs')
    run(2, 'rustc', '--edition=2024', *flags, work/'bounds.rs', '-o', work/'bounds', cwd=rust)
    return run(2, './bounds')


def tests(data):
    lines = ['pub fn test_cp_session_cases_refusals() -> bool:', '\tfacets no_gc, fuel',
             '\tvar dst: FixedArray[u8,64]=fixed_new()']
    messages = {}
    for line in data.splitlines():
        kind, *args, code, detail = line.split('\t')
        if kind == 'launch':
            bits, column = args
            msg = json.loads(detail).encode()
            assert messages.setdefault(code, msg) == msg
            call = f'cp_session_launchable(now_bits: {bits}, column: {column})'
        else:
            assert kind == 'action'
            action, total, expected, actual = args
            call = f'cp_session_preflight(action: {action}, total: {total}, expected: {expected}, actual: {actual})'
        lines.append(f'\tif {call}!={code}: return false')
    for code, msg in messages.items():
        n = len(msg)
        if n:
            lines.append(f'\tif cp_session_boot_error(code: {code}, edit dst: dst.as_mut_slice().take_mut({n-1}))!=0: return false')
        lines.append(f'\tif cp_session_boot_error(code: {code}, edit dst: dst.as_mut_slice().take_mut({n}))!={n}: return false')
        lines.extend(f'\tif dst[{i}]!={byte}: return false' for i, byte in enumerate(msg))
    # With no writable cell, status 8 precedes even a nonfinite delta.
    lines.extend(['\tvar cell: FixedArray[u64,1]=fixed_new()', '\tcell[0]=19',
                  '\tif cp_session_advance(edit clock: cell.as_mut_slice().take_mut(0), delta: 0x7ff0000000000000)!=8: return false',
                  '\treturn cell[0]==19', ''])
    return '\n'.join(lines)


EDITS = [
    ('action_order', 'if action>=total: return 9\n\tif actual!=expected: return 11',
     'if actual!=expected: return 11\n\tif action>=total: return 9'),
    ('message_space', 'src.len>dst.len', 'src.len>=dst.len'),
    ('message_copy', 'dst[i]=src[i]', 'dst[i]=0'),
    ('zero_time', 'now>=0.0', 'now>0.0'),
    ('launch_max', 'now<=9007199254740991.0', 'now<9007199254740991.0'),
    ('column', 'if not column: return 2', 'if column: return 2'),
    ('unknown', 'if action>=total: return 9', 'if action>total: return 9'),
    ('arity_error', 'if actual!=expected: return 11', 'if actual!=expected: return 9'),
    ('no_cell', 'if clock.len==0: return 8', 'if clock.len==0: return 3'),
]
