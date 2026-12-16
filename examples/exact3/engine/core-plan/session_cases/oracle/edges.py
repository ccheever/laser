"""Replay selection and boundary cases separately from whole-test traces."""
from pathlib import Path
import shutil

import suite


def harvest(run, rust, work, flags):
    # settings() already extracted the pinned region, effects and parent code.
    dest = work / 'settings'
    src = rust / 'engine/core-plan/src'
    mount = (src/'state/mount.rs').read_text()
    gate = mount.split('    if SELECT & crate::STATEFUL', 1)[1].split(' {', 1)[0]
    (dest/'mount_gate.rs').write_text(
        'fn active(SELECT:u32,stateful_flag:bool)->bool { !(SELECT & STATEFUL' + gate + ') }')
    text = (src/'state.rs').read_text()
    start = text.index('    fn sampled<T>(')
    (dest/'sampled.rs').write_text('impl Clock {\n' + text[start:text.index('\n    fn invocation(',start)] + '\n}')
    shutil.copyfile(suite.HERE/'edges.rs', dest/'edges.rs')
    run(2, 'rustc', '--edition=2024', *flags, dest/'edges.rs', '-o', work/'edges', cwd=rust)
    return run(2, './edges')


def rows(text):
    data = {}
    for line in text.splitlines():
        op, raw = line.split('\t')
        values = list(map(int, raw.split(',')))
        data.setdefault('edges_' + op, []).append((op, values))
    assert {v[-1] for _, v in data['edges_region']} == {0, 1, 5, 7}
    assert {v[-1] for _, v in data['edges_prepare']} == {0, 1, 2, 3}
    return data


def invalid_parent():
    # The plan constructs u8 node types, even binding pairs and valid spans.
    # These are the additional ABI refusals for malformed callers.
    return """
pub fn test_cp_session_cases_parent_abi() -> bool:
\tfacets no_gc, fuel
\tvar words: FixedArray[u64,2]=fixed_new()
\tlet selection=CP_LINKS_WINDOWS
\tif cp_session_parent(selection:, node: 255, pool: b"", bindings: words.as_slice().take(0))!=0: return false
\tif cp_session_parent(selection:, node: 256, pool: b"", bindings: words.as_slice().take(0))!=8: return false
\tif cp_session_parent(selection:, node: 0xffffffff, pool: b"", bindings: words.as_slice().take(0))!=2: return false
\tif cp_session_parent(selection:, node: 4, pool: b"", bindings: words.as_slice().take(1))!=8: return false
\twords[0]=as_u64(CP_LISTS_VIRTUALIZED)
\twords[1]=0x100000000
\tif cp_session_parent(selection:, node: 4, pool: b"", bindings: words.as_slice())!=8: return false
\twords[1]=1
\tif cp_session_parent(selection:, node: 4, pool: b"", bindings: words.as_slice())!=8: return false
\twords[1]=0
\treturn cp_session_parent(selection:, node: 4, pool: b"", bindings: words.as_slice())==0
"""
