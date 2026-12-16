"""Check private invariants missed by sampled faults, then replay each change."""
from pathlib import Path

def cases():
    return ''.join(p.read_text() for p in sorted(Path('oracle/cases').glob('*.lsrk')))

def verify(work,laser,run,src,report):
    tests=Path('oracle/guards.lsrk').read_text()+cases()
    program=work/'guards.lsrk'
    program.write_text(src+tests)
    run(2,[laser,'test',program.name])
    for file,before,after,case in [
        ('parts','if q[3]>n: q[3]=n','if true: q[3]=n','second_pair'),
        ('export','s.len<12','s.len<=12','directory_header'),
        ('export','n>(s.len-12)/4','n>=(s.len-12)/4','directory_header'),
        ('export','n>(s.len-12)/4','false','directory_header'),
        ('sort','missing>1','missing>2','missing_flag'),
        ('sort','for i in 0..<2:', 'for i in 0..<1:', 'text_order'),
        ('export','if bytes>left or left>0x7fffffffffffffff: return -1\n\treturn as_i64(left-bytes)',
         'if left>0x7fffffffffffffff: return -1\n\treturn as_i64(left-%bytes)','charge_overrun'),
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
