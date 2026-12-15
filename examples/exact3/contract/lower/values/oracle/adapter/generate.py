"""Build independent Rust bodies only in a test module, after both stock suites."""
import os, re, shutil
from pathlib import Path
here=Path(__file__).resolve().parent

def generated(tree,work,run):
    overlay=work/'adapted'
    lower=overlay/'contract/lower/src'
    original=tree/'contract/lower/src'
    test=lower/'values/generated'
    test.mkdir(exist_ok=True)
    for mod in ['edits','box_transform','containment','overflow','contain','metrics']:
        data=(original/(mod+'.rs')).read_text().split('#[cfg(test)]')[0]
        if mod=='overflow':data=data.replace("Overflow<'a>(Vec<Case","Overflow<'a>(pub(crate) Vec<Case")
        if mod=='containment':data=data.replace('use crate::{err, values, LowerError};','use crate::{err, LowerError}; use super::reference as values;')
        (test/(mod+'.rs')).write_text(data)
    data=(original/'values.rs').read_text()
    # Keep free functions verbatim, avoiding duplicate inherent methods.
    source=data[:data.index("impl crate::Lowerer<'_>")]+data[data.index("pub(crate) fn check_style_value("):]
    source=source[:source.index('#[cfg(test)]\nmod tests;')]
    source=source.replace('use crate::{edits, err,','use super::edits; use crate::{err,')
    source=source.replace('fn constant_text(', 'pub(super) fn constant_text(')
    source+='\nuse super::super::tests;\n'
    (test/'reference.rs').write_text(source)
    (test/'reference').mkdir(exist_ok=True)
    shutil.copy(original/'values/prop_syntax.rs',test/'reference/prop_syntax.rs')
    grid=(original/'values/style_syntax.rs').read_text()
    (test/'reference/style_syntax.rs').write_text(grid[:grid.index('impl crate::Lowerer')]+grid[grid.index('/// Syntax consumed'):])
    (test/'grid.rs').write_text('use super::*;\n'+grid[grid.index('pub(crate) fn grid_tokens('):])
    shutil.copy(here/'generated.rs',lower/'values/generated.rs')
    values=lower/'values.rs'
    if 'mod generated;' not in values.read_text():
        with values.open('a') as f:f.write('\n#[cfg(test)] mod generated;\n')
    os.environ.pop('CL_VALUES_TRACE',None)
    log=run('generated_parsers','cargo','test','--offline','--locked','-p','contract-lower','--lib',
        'values::generated::cross_check','--','--nocapture','--test-threads=1',cwd=overlay,rung=2)
    assert 'test result: ok.' in log
    results={k:int(n) for k,n in re.findall(r'compared (\w+) (\d+)',log)}
    listed=(here/'generated.rs').read_text().split('for name in [')[-1].split(']')[0]
    assert set(results)==set(re.findall(r'"(\w+)"',listed)) and min(results.values())>=1000000,results
    wide=int(re.search(r'wide stream (\d+) literal bytes',log)[1])
    assert wide>2**32
    return results,wide
