"""Exercise primitive writes with full payloads and replay length decisions in K."""
from pathlib import Path
import shutil

import suite


def build(run, work, laser):
    template = (suite.HERE / 'turns.lsrk').read_text()
    source = suite.subset(['cp_session_candidate']) + template[template.index('const CP_SESSION_CASES_WRITE:'):]
    source += '''
pub fn cp_session_cases_value(tag: u32, edit data: Slice[u8]) -> u32:
\tfacets no_gc, fuel
\treturn cp_session_cases_write(tag:, edit value: data)
'''
    (work/'write.lsrk').write_text(source)
    run(1, laser, 'build', 'write.lsrk', '--lean', '--release', '--emit-abi', 'write_abi',
        '--static-lib', 'write_abi/libwrite.a')


def harvest(run, work, rust, flags):
    shutil.copyfile(Path(__file__).with_suffix('.rs'), work/'values.rs')
    run(2, 'rustc', '--edition=2024', '-Copt-level=3', *flags, work/'values.rs',
        '-L', work/'write_abi', '-lstatic=write', '-o', work/'values', cwd=rust)
    data = run(2, './values')
    run(2, './values', '--skip', seed='write_bypass')
    return data


def tests(data):
    lines = ['pub fn test_cp_session_cases_write_limit() -> bool:', '\tfacets no_gc',
             '\tvar header: FixedArray[u8,5]=fixed_new()', '\theader[0]=2']
    for row in data.splitlines():
        op, *args = row.split('\t')
        if op == 'outcomes':
            continue
        assert op == 'length'
        n, status = map(int, args)
        lines.extend(f'\theader[{i}]={byte}' for i, byte in enumerate(n.to_bytes(4, 'little'), 1))
        lines.append('\tif cp_session_verdict(use_case: CP_SESSION_CASES_WRITE, '
                     f'status: ce_checked_length(s: header.as_slice(), capture: false))!={status}: return false')
    return '\n'.join([*lines, '\treturn true', ''])
