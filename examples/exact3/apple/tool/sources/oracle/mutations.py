"""The changed program must be detected by its own section's replay."""
import csv
from pathlib import Path
import replay
import sweep

def check(folder,env,pin,unit):
    if unit=='vectors':
        rows=[x for x in open('oracle/vectors.txt') if x.startswith('swift ')]
        tests='\n'.join([*replay.tests(rows),*replay.vector_edges()])
        pre='\n'.join(Path(p).read_text() for p in ('vendor/base/text.lsrk','writer.lsrk'))
        record=sweep.sweep(folder,env,pin,unit,'\n'+pre+'\n',tests)
    elif unit in ('paths','api'):
        kinds=['api'] if unit=='api' else ['join','sdk']
        rows=[x for x in open('oracle/vectors.txt') if x.split()[0] in kinds]
        tests='\n'.join(replay.tests(rows))
        if unit=='api':
            tests+='\n'+Path('oracle/api-edge.lsrk').read_text()
            pre=Path('vendor/base/text.lsrk').read_text()+'\n'+Path('writer.lsrk').read_text()
        else:
            text=Path('images.lsrk').read_text()
            pre=text[text.index('fn at_sources_write('):text.index('const AT_SOURCES_IMAGE_LOAD_HOOKS')]
        record=sweep.sweep(folder,env,pin,unit,'\n'+pre+'\n',tests)
    else:
        record=sweep.survey(folder,env,pin,unit)
    rows=list(csv.DictReader(Path('oracle/'+unit+'.tsv').open(),delimiter='\t'))
    if not rows: raise RuntimeError('no faults run')
    record.update(seeded=len(rows),refused=sum(x['result']=='refused' for x in rows))
    return record

if __name__=='__main__':
    import check as driver,sys,os
    for unit in sys.argv[1:]:
        print(check(driver.folder,driver.native,os.environ['K_PIN'],unit),flush=True)


def unresolved():
    exceptions=Path('mutation-survivors.tsv')
    equivalent={}
    if exceptions.exists():
        for x in csv.DictReader(exceptions.open(),delimiter='\t'):
            assert x['reason']
            equivalent[tuple(x[c] for c in ('file','line','was','became','source'))]=x['reason']
    pending=[]
    for tsv in sorted(Path('oracle').glob('*.tsv')):
        for x in csv.DictReader(tsv.open(),delimiter='\t'):
            if x['result']=='refused': continue
            key=tuple(x[c] for c in ('file','line','was','became','source'))
            if x['result']!='SURVIVED' or key not in equivalent:
                pending.append(x)
            else:
                del equivalent[key]
    assert not equivalent,'obsolete equivalence'
    return pending
