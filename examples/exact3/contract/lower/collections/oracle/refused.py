"""Recheck sampled guards with boundary inputs and a failing occurrence provider."""
import os
from pathlib import Path
import subprocess
import tempfile

from focus import focus
from join import library, src, stage


def run(work, name, body, count, failure=None):
    path = work/('test_'+name+'.lsrk')
    path.write_text(body)
    result = subprocess.run([os.environ['LASER'],'test',path.name], cwd=work, text=True,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    output = result.stdout
    (work/(name+'.log')).write_text(output)
    if failure:
        assert result.returncode == 1 and 'FAIL test_cl_col_'+failure in output, output
        assert f'{count-1}/{count} passed' in output, output
    else:
        assert result.returncode == 0 and f'{count}/{count} passed' in output, output
    print(name, output.strip().splitlines()[-1], flush=True)


def change(source, before, after):
    assert source.count(before) == 1, before
    return source.replace(before, after)


def verify(work):
    stage(work)
    code = library()
    tests = (src/'oracle/handles.lsrk').read_text()
    fields = focus(code, tests, 'field_facts')
    document = focus(code, tests, 'document_view')
    for source, test, faults in [
        (fields, 'fields', [
            ('generation', 'generation==0 or generation==CL_NONE or entity==CL_NONE',
             'generation==0 and generation==CL_NONE or entity==CL_NONE')]),
        (document, 'document', [
            ('negation', 'expr.tag!=12 or expr.op!=0', 'expr.tag!=12 and expr.op!=0'),
            ('end', 'while i<uses.len:', 'while i<=uses.len:'),
            ('attr', 'node!=attr.node', 'false')])
    ]:
        run(work, test, source, 1)
        for name, before, after in faults:
            run(work, name, change(source, before, after), 1, test)

    # The interner only publishes aux 0 and 1 for an ID. Also test the
    # defensive carrier check with an intentionally malformed type loan.
    loan = change(fields, 'types[6]=1', 'types[6]=2')
    loan = change(loan, 'reply[1]!=14 or reply[2]!=13 or reply[4]!=6',
                  'reply[1]!=8 or reply[2]!=13 or reply[4]!=0')
    run(work, 'loan', loan, 1)
    run(work, 'carrier', change(loan, 'ty.aux<=1', 'ty.aux<=2'), 1, 'fields')

    # A nonempty span table can loop indefinitely with <= at convergence.
    # An empty one exposes the same mutant on its very first table read.
    empty = focus(code, """
pub fn test_cl_col_empty_0() -> bool:
  facets no_gc, fuel
  var key: FixedArray[u32,4]=fixed_new()
  return cl_origin_has_write(table: key.as_slice().take(0), at: key.as_slice())==CL_NONE
""", 'actions')
    run(work, 'empty', empty, 1)
    run(work, 'search', change(empty, 'while lo<hi:', 'while lo<=hi:'), 1, 'empty_0')

    tests = (src/'oracle/refused.lsrk').read_text()
    at = tests.index('pub fn test_cl_col_generation_0')
    source = focus(code, tests[at:], 'arguments')
    run(work, 'coercion', source, 1)
    guard = 'types.len<3 or generation==0 or generation==CL_NONE'
    run(work, 'coercion_zero', change(source, guard,
        'types.len<3 or generation==0 and generation==CL_NONE'), 1, 'generation_0')

    # Refuse the first occurrence in this temporary module only.
    service = work/'occurrences.lsrk'
    guard = 'if not rows.push(row): return 4294967295'
    service.write_text(change(service.read_text(), guard, 'if id==0: return 4294967295\n  '+guard))
    source = focus(code, tests[:at], 'arguments')
    check = 'if parent==CL_NONE: return CL_NONE'
    assert source.count(check) == 2
    run(work, 'baseline', source, 2)
    for name in ('margin', 'argument'):
        entry = 'cl_col_margin_source' if name == 'margin' else 'cl_col_write_visits'
        start = source.index('fn '+entry+'(')
        body = source[:start]+source[start:].replace(check, 'if false: return CL_NONE', 1)
        run(work, name, body, 2, 'parent_'+name+'_0')

    # Replay only the first function lookup, now expecting allocation failure.
    first = change(document, 'for i in 0..<16:', 'for i in 1..<2:')
    first = change(first, 'if i==1 and r!=2:', 'if i==1 and r!=CL_NONE:')
    run(work, 'visit', first, 1)
    run(work, 'missing_visit', change(first, 'if id==CL_NONE: return CL_NONE',
                                     'if false: return CL_NONE'), 1, 'document')


if __name__ == '__main__':
    target = Path(os.environ.get('CARGO_TARGET_DIR', tempfile.gettempdir())).resolve()
    target.mkdir(parents=True, exist_ok=True)
    verify(Path(tempfile.mkdtemp(prefix='refused.', dir=target)))
