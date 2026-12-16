"""Check private invariants missed by sampled faults, then replay each change."""
from pathlib import Path

def verify(work,laser,run,src,report):
    tests=Path('oracle/guards.lsrk').read_text()
    program=work/'guards.lsrk'
    program.write_text(src+tests)
    run(2,[laser,'test',program.name])
    for file,before,after,case in [
        ('sort','if missing==1:', 'if false:', 'missing_name'),
        ('projection','(platform or exact) and','(platform or exact) or','no_fallback'),
        ('cascade_rows','\n\treturn false\n','\n\treturn true\n','full_table'),
    ]:
        path=Path(file+'.lsrk')
        body=path.read_text()
        assert body.count(before)==1
        altered=body.replace(before,after)
        sibling=work/path
        try:
            if body in src:
                program.write_text(src.replace(body,altered)+tests)
            else:
                assert sibling.read_text()==body
                sibling.write_text(altered)
                program.write_text(src+tests)
            out=run(2,[laser,'test',program.name],True)
            assert 'FAIL test_cli_fe_'+case in out
            report['rungs']['2'][-1].update(file=file,fault=[before,after],case=case)
        finally:
            if body not in src: sibling.write_text(body)
            program.write_text(src+tests)
