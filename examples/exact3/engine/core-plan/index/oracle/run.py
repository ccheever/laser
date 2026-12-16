"""Reuse the lead's exact join, vector producer and report parser."""
import json
from pathlib import Path
import shutil
import sys

ROOT = Path.cwd()
GROUP = ROOT / "index"
sys.path.insert(1, str(ROOT / "oracle"))
import check as parent
from check import WORK, LASER, run, evidence
from trace import join


def charges(data):
    source = """
fn cp_index_construct(estimate, status, charge: u64) -> bool:
    facets no_gc, fuel
    var s=cp_index_empty()
    var saved=cp_index_empty()
    var nodes: Arena[CpIndexNode]=arena_new(0)
    var bytes: Arena[u8]=arena_new(0)
    var undo: Arena[CpIndexUndo]=arena_new(0)
    var ranges: Arena[u64]=arena_new(0)
    var msg: FixedArray[u64,10]=fixed_new()
    var ends: FixedArray[u32,1]=fixed_new()
    msg[0]=estimate
    let actual=cp_index_message(edit s:, edit saved:, edit nodes:, edit bytes:, edit undo:, edit ranges:, op: 0, key: b"", ends: ends.as_slice().take(0), edit msg: msg.as_mut_slice())
    return as_u64(actual)==status and msg[9]==charge

pub fn test_cp_index_construct() -> bool:
    facets no_gc, fuel
"""
    for line in data.splitlines():
        if line.startswith("max"):
            _, leading, viewport, expected = line.split()
            source += f'    if f64_to_bits(cp_index_max(total: 0.0, trailing: 0.0, leading: f64_from_bits({leading}), viewport: f64_from_bits({viewport})))!={expected}: return false\n'
            continue
        estimate, status, charge = line.split()
        source += f'    if not cp_index_construct(estimate: {estimate}, status: {status}, charge: {charge}): return false\n'
    return (source + '    return true\n').replace('    ', '\t')


def main():
    oracle = GROUP / 'oracle'
    run(2, 'rustc', '--edition=2024', '--cfg', 'test', '-Adead_code', oracle / 'charges.rs', '-o', 'charges')
    data = run(2, './charges')
    if data != (oracle / 'charges.tsv').read_text():
        raise ValueError('constructor vectors changed')
    (WORK / 'charge.lsrk').write_text(join() + charges(data) + (oracle/'refusal.lsrk').read_text())
    run(1, LASER, 'verify', 'charge.lsrk', '--lean')
    run(2, LASER, 'test', 'charge.lsrk', counts={'vectors': len(data.splitlines())})


if __name__ == '__main__':
    if sys.argv[1:] == ["bench"]:
        from bench import measure
        measure()
        shutil.rmtree(WORK)
        sys.exit(0)
    try:
        main()
    except Exception as error:
        evidence['failure'] = str(error)
        print('Build retained at', WORK)
        raise
    else:
        shutil.rmtree(WORK)
    finally:
        (GROUP / 'evidence.json').write_text(json.dumps(evidence, indent=2) + '\n')
