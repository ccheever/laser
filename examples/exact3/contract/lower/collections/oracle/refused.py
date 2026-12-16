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


def envelope_failures(work):
    stage(work)
    code=library()
    # Deterministic allocation refusals on the first attempted append.
    for name, declaration, args, site in [
        ('work', 'var work: Arena[u64]=arena_new(0)', 'cl_col_work_cells(edit work:)', 'work.push(0)'),
        ('site', 'var sites: Arena[PlanWriteSite]=arena_new(0)\n  var words: FixedArray[u32,7]=fixed_new()',
         'cl_col_sites(writes: words.as_slice(), edit sites:)', 'sites.push(PlanWriteSite(')
    ]:
        test=f"""pub fn test_cl_col_push_{name}_0() -> bool:
  facets fuel
  {declaration}
  return not {args}
"""
        selected=focus(code,test,'envelope')
        guard=next(line for line in selected.splitlines() if 'if not '+site in line)
        assert guard.endswith(': return false')
        refusal=guard.replace('if not ', 'if i==0 or not ')
        failed=change(selected,guard,refusal)
        run(work,'refuse_'+name,failed,1)
        accepted=change(failed,refusal,refusal.replace('return false','return true'))
        run(work,'accept_'+name,accepted,1,'push_'+name+'_0')

    # A provider returning PLAN_CAPACITY with both counts zero cannot
    # be retried by increasing the caller's scratch. No bytes are ready.
    path=work/'plan.lsrk'
    original=path.read_text()
    start=original.index('pub fn plan_open(')
    at=original.index('\treturn plan_decode_admitted(',start)
    path.write_text(original[:at]+'\tif data.len==0: return plan_error(tag: PLAN_CAPACITY, x: 0, y: 0)\n'+original[at:])
    try:
        selected=focus(code,"""
pub fn test_cl_col_no_growth_0() -> bool:
  facets fuel
  var meta: FixedArray[u32,15]=fixed_new()
  meta[10]=CL_NONE
  meta[11]=CL_NONE
  var ends: FixedArray[u32,4]=fixed_new()
  var body: FixedArray[u8,1]=fixed_new()
  var dst: FixedArray[u8,1]=fixed_new()
  var scratch: FixedArray[u32,1]=fixed_new()
  var map: FixedArray[u64,1]=fixed_new()
  var receipt: FixedArray[u64,12]=fixed_new()
  return cl_col_job_save(meta: meta.as_slice(), source: b"", ends: ends.as_slice(), writes: ends.as_slice().take(0), data: b"", edit body: body.as_mut_slice(), edit scratch: scratch.as_mut_slice(), edit map: map.as_mut_slice(), edit receipt: receipt.as_mut_slice(), edit dst: dst.as_mut_slice())==0
""",'envelope')
        run(work,'no_growth',selected,1)
        run(work,'retry_without_growth',change(selected,'err.x>err.y','err.x>=err.y'),1,'no_growth_0')
    finally:
        path.write_text(original)


def verify(work):
    envelope_failures(work)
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
