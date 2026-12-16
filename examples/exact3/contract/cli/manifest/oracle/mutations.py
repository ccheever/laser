"""Rejoin the source for every mutation. No generated ABI is an input."""
import csv
import shutil
from group_runner import run,work,evidence,failures

def sweep(only=None):
    folder=work/('focused' if only else 'negative')
    folder.mkdir(exist_ok=True)
    for path in [*work.glob('*.lsrk'),work/'order',work/'frames',work/'native.py',work/'compare.rs']:
        shutil.copyfile(path,folder/path.name)
    cmd='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; exec python3 native.py'
    for name in (folder/'order').read_text().split():
        if only and name not in only: continue
        # The schema table is compared byte for byte. Plan messages are vendored.
        if name in ("schema_data","messages"): continue
        dest=work/(name+'-sample.tsv')
        args=['kmutate',name+'.lsrk','--root','.', '--max','3','--jobs','2',
              '--seed','1','--timeout','180','--out',dest,'--run',cmd]
        run(2,'sample_'+name,args,cwd=folder,exits=(0,1))
        rows=list(csv.DictReader(dest.open(),delimiter='\t'))
        refused=sum(r['result']=='refused' for r in rows)
        survived=[r for r in rows if r['result']=='SURVIVED']
        print(name,len(rows),refused,survived)
        evidence['rungs']['2'][-1].update(seeded=len(rows),refused=refused,survivors=survived)
        if not rows or len(rows)!=refused:
            failures.append('sample_'+name)
    if only: return
    # Removing a shared-batch publication or changing its ID must change
    # the observed Rust answer even when the adapter still invokes K.
    for module in ['strings','context']:
        src=folder/(module+'.lsrk')
        good=src.read_text()
        push='return cli_diagnostic_push(edit rows:, batch:, row:)'
        assert good.count(push)==1
        for action,bad in [
            ('omit','return true'),
            ('replace',push.replace('row:)', 'row: cli_diagnostic(phase: row.pass, id: '+('3' if module=='strings' else '8')+', message: row.message, span: row.span, file: row.file, related: row.related))'))
        ]:
            step=action+'_diagnostic_'+module
            try:
                src.write_text(good.replace(push,bad))
                output=run(2,step,['python3','native.py'],cwd=folder,exits=(1,))
                assert 'panicked at compare.rs' in output and 'assertion' in output, output[-600:]
                evidence['rungs']['2'][-1].update(refused=1)
            finally:
                src.write_text(good)
