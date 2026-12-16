"""Inject an occurrence allocation refusal in scratch, then check both callers."""
import os
from pathlib import Path
import subprocess
import tempfile

from focus import focus
from join import library, src, stage


def verify(work):
    stage(work)
    service = work/'occurrences.lsrk'
    code = service.read_text()
    guard = 'if not rows.push(row): return 4294967295'
    assert code.count(guard) == 1
    service.write_text(code.replace(guard, 'if id==0: return 4294967295\n  '+guard))
    tests = (src/'oracle/refused.lsrk').read_text()
    source = focus(library(), tests, 'arguments')
    check = 'if parent==CL_NONE: return CL_NONE'
    assert source.count(check) == 2
    for name in ('baseline', 'margin', 'argument'):
        body = source
        if name != 'baseline':
            entry = 'cl_col_margin_source' if name == 'margin' else 'cl_col_write_visits'
            start = source.index('fn '+entry+'(')
            body = source[:start]+source[start:].replace(check, 'if false: return CL_NONE', 1)
        path = work/(name+'.lsrk')
        path.write_text(body)
        run = subprocess.run([os.environ['LASER'],'test',path.name], cwd=work, text=True,
                             stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        output = run.stdout
        (work/(name+'.log')).write_text(output)
        if name == 'baseline':
            assert run.returncode == 0 and '2/2 passed' in output, output
        else:
            assert run.returncode == 1 and '1/2 passed' in output, output
            assert 'FAIL test_cl_col_parent_'+name+'_0' in output, output
        print(name, output.strip().splitlines()[-1], flush=True)


if __name__ == '__main__':
    target = Path(os.environ.get('CARGO_TARGET_DIR', tempfile.gettempdir())).resolve()
    target.mkdir(parents=True, exist_ok=True)
    verify(Path(tempfile.mkdtemp(prefix='refused.', dir=target)))
