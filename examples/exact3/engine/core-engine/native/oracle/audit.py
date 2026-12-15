"""The external review's surviving mutations and the input inventory."""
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
                              'f32_from_bits(style[6])<=0.0','axis_sign'),
        ('X2','transfer','(exponent<<23)+fraction','(exponent<<23)|fraction','carry'),
        ('X3','navigation','(as_u64(r[root+13])<<32)|as_u64(r[root+14])',
                           '(as_u64(r[root+14])<<32)|as_u64(r[root+13])','key_order'),
        ('X4','navigation','return ce_native_error(tag:11,detail:name)','return 0','scroll_names'),
        ('X5','presentation','for j in 0..<32:', 'for j in 0..<31:', 'last_stop'),
        ('X6','navigation','c==1564','c==1565','arabic_mark'),
        ('X7','field','if password: dst[4]=11','if password: dst[4]=12','password'),
        ('X10','field','q.b-q.a>8','q.b-q.a>=8','section'),
        ('X12','navigation','return ce_native_error(tag:10,detail:name)','return 0','scroll_names')]
    results=[]
    for label,module,old,new,test in faults:
        source=suite(module,test)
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
    snapshots=sorted((d for d in (root/'base/snapshot').iterdir()
                      if d.is_dir() and d.name.isdigit()),key=lambda d:int(d.name))
    versions={}
    for path in sorted(Path('vendor/base').glob('*.lsrk')):
        data=path.read_bytes()
        matches=[d.name for d in snapshots if (d/path.name).is_file()
                 and (d/path.name).read_bytes()==data]
        versions[path.name]=matches[-1] if matches else None
        assert versions[path.name]==snapshots[-1].name,(path,versions,snapshots[-1])
        assert data==(root/'base'/path.name).read_bytes(),path
    print('base snapshots',versions,flush=True)
    dependencies={}
    for folder,source in [('schema','kernel/schema'),('location','location')]:
        for path in sorted((Path('vendor')/folder).glob('*.lsrk')):
            directory='build' if path.name=='rows.lsrk' else ''
            original=root/source/directory/path.name
            assert path.read_bytes()==original.read_bytes(),(path,original)
            dependencies[str(path)]=str(original)
    text=Path('vendor/base/text.lsrk').read_bytes()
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
    return dict(unique_paths=len(own),base=versions,dependencies=dependencies,unicode_tables=len(tables),
                command='rustc --edition=2021 -O ../../../base/oracle/unicode.rs -o unicode && ./unicode')
