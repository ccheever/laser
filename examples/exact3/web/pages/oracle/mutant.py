"""Run committed witnesses only. Each worker's outputs are local to its copy."""
import re, sys
from pathlib import Path
import fragments, known, limits, observed
from check import cases, literal, run, laser, work
from stage import stage_k


def vectors(source):
    return '\n'.join([limits.merge_guard(source),*(p.read_text() for p in sorted(Path('oracle/guards').glob('*.lsrk'))),cases(),fragments.vectors(literal),observed.vectors(literal),
        known.vectors(literal),limits.width_test(source),Path('oracle/private.lsrk').read_text(),
        Path('oracle/audit.lsrk').read_text()])


def focused(tests, path):
    # Include helpers and the tests calling this file. The second stage
    # catches transitive uses by running the complete vector set.
    names=set(re.findall(r'(?m)^(?:pub )?fn (\w+)\(',path.read_text()))
    if path.name=='common.lsrk': names.add('web_pages_merge_more')
    def needed(block):
        return not block.startswith('pub fn test_') or names.intersection(re.findall(r'\b(\w+)\(',block))
    blocks=re.split(r'(?m)(?=^(?:pub )?fn )',tests)
    result=''.join(b for b in blocks if needed(b))
    assert 'pub fn test_' in result,path
    return result


if __name__=='__main__':
    source=stage_k(work)
    tests=vectors(source)
    if len(sys.argv)>1:
        tests=focused(tests,Path(sys.argv[1]))
    replay=work/'replay.lsrk'
    replay.write_text(source+'\n'+tests)
    wasm=work/'mutant.wasm'
    run(laser,'build',replay,'--target=wasm32','-o',wasm)
    assert int(run('node','oracle/wasm.mjs',wasm))==tests.count('pub fn test_')
