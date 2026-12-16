"""Retry surviving kmutate edits against strengthened assertions.

The mutation tool reports the line and token, not the column. Exercise
every matching token on that line, rejecting a timeout or build failure.
"""
import csv, json, os, re, shutil, subprocess, sys
from pathlib import Path

def regress(work, rows):
    # Rebuild both native variants even when the wasm sweep is cached.
    import limit
    bounds=limit.check(work)
    print('native ancestry boundary',len(bounds['original']),bounds['dropped_guard'][-1],flush=True)
    home=Path.cwd()
    dest=work/'recheck'
    dest.mkdir(exist_ok=True)
    for path in home.glob('*.lsrk'):
        shutil.copyfile(path,dest/path.name)

    def test():
        return subprocess.run([sys.executable,'-B',home/'oracle/mutate.py'],cwd=dest,
                              text=True,capture_output=True)

    unchanged=test()
    assert unchanged.returncode==0,unchanged.stderr[-600:]
    report=[]
    for row in rows:
        src=dest/row['file']
        original=(home/row['file']).read_text()
        lines=original.splitlines(keepends=True)
        n=int(row['line'])-1
        before=lines[n]
        needle=re.escape(row['was'])
        if row['was'] in ['or','and','true','false','not']:
            needle=r'\b'+needle+r'\b'
        elif row['was'] in ['<','>']:
            needle=r'(?<![<>])'+needle+r'(?![<>=])'
        columns=[]
        for occurrence in re.finditer(needle,before):
            replacement='' if row['became']=='(removed)' else row['became']
            lines[n]=before[:occurrence.start()]+replacement+before[occurrence.end():]
            src.write_text(''.join(lines))
            try:
                p=test()
                status=p.returncode!=0 and 'AssertionError' in p.stderr
                print(row['file'],row['line'],occurrence.start(),status,flush=True)
                if not status: print(p.stderr[-460:],flush=True)
                columns.append([occurrence.start(),status])
            finally:
                src.write_text(original)
        assert columns,(row,before)
        report.append(dict(row,columns=columns))
    return report

def load(path):
    with path.open() as stream:
        return list(csv.DictReader(stream,delimiter='\t'))

if __name__=='__main__':
    work=Path(os.environ['TMPDIR'])
    rows=load(Path('oracle/regress.tsv'))
    if len(sys.argv)>1:
        rows=[r for r in rows if r['file'] in sys.argv[1:]]
    assert rows
    result=regress(work,rows)
    (work/'rechecked.json').write_text(json.dumps(result,indent=2)+'\n')
    assert all(ok for r in result for _,ok in r['columns'])
