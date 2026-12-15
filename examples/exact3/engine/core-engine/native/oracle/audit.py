"""The external review's three surviving mutations and the input inventory."""
import csv
import os
from pathlib import Path
from tempfile import TemporaryDirectory
from mutate import suite

def semantic(run):
    faults = [
        ('M1','transfer','radius>=0.0','radius>0.0','lift_limits'),
        ('M3','dialogs','if part==5: return ce_native_error(tag:9,detail:r[i+21])',
                         'if part==5: part=0','alert_part'),
        ('M7','presentation','f32_from_bits(style[6])<0.0',
                              'f32_from_bits(style[6])<=0.0','axis_sign')]
    results=[]
    for label,module,old,new,test in faults:
        source=suite(module)
        assert source.count(old)==1
        with TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
            path=Path(tmp)/('audit_'+label+'.lsrk')
            path.write_text(source.replace(old,new))
            run(os.environ['LASER'],'test',path,refuse=True,
                expected='FAIL test_ce_native_'+test)
        results.append(dict(id=label,file=module+'.lsrk',was=old,became=new,refused_by=test))
    return results

def inventory(run,tmp):
    root=Path('../../..')
    text=Path('vendor/base/text.lsrk').read_bytes()
    assert text==(root/'base/snapshot/006/text.lsrk').read_bytes()
    assert text==(root/'base/text.lsrk').read_bytes()
    assert Path('vendor/schema/gradient.lsrk').read_bytes()==(root/'kernel/schema/gradient.lsrk').read_bytes()
    run('rustc','--edition=2021','-O',root/'base/oracle/unicode.rs','-o',tmp/'unicode')
    tables=run(tmp/'unicode').splitlines()
    assert tables and all(t.encode() in text.splitlines() for t in tables)
    with open('coverage.csv') as f:
        own=[r['rust_path'] for r in csv.DictReader(f)]
    assert own and len(own)==len(set(own))
    for path in [Path('../coverage.csv'),*Path('..').glob('*/coverage.csv')]:
        if path.resolve()==Path('coverage.csv').resolve(): continue
        with path.open() as f:
            collisions=set(own)&{row.get('rust_path') for row in csv.DictReader(f)}
            assert not collisions,(path,collisions)
    return dict(unique_paths=len(own),base_text='006',unicode_tables=len(tables),
                command='rustc --edition=2021 -O ../../../base/oracle/unicode.rs -o unicode && ./unicode')
