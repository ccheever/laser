from collections import Counter
import re,csv,hashlib,os
from pathlib import Path as P

def verify(src):
    # Rebuild deterministic changes in one test graph. Each private
    # clone has the same inputs as its unchanged control.
    changes=[
        ('selection.lsrk','if names[i]!=active: continue','if names[i]==active: continue'),
        ('flight.lsrk','state.flying=n','state.flying=0'),
        ('reader.lsrk','return value==0','return value!=0'),
        ('cursor.lsrk','cursor[0]=outlet','cursor[0]=0'),
        ('mounts.lsrk','if not available: return 1','if not available: return 0'),
        ('visits.lsrk','or start>end-2','or start>=end-2'),
        ('actions.lsrk','if intent==2','if intent==1'),
        ('names.lsrk','ends[count]=start+name.len','ends[count]=start'),
        ('covered.lsrk','if node==0: continue','if node!=0: continue'),
        ('cache.lsrk','return 3+moved.len','return 2+moved.len'),
        ('routing.lsrk','row[0]=ordinal','row[0]=0'),
        ('navigation.lsrk','if phase==3 and ok','if phase==3 and not ok'),
        ('dialogs.lsrk','if not accepted: return 0','if accepted: return 0'),
        ('guards.lsrk','if (flags&8)!=0','if (flags&8)==0'),
        ('diagnostic.lsrk','return held','return 0'),
    ]
    for file,before,after in changes:
        body=re.sub('^from .*\n','',P(file).read_text(),flags=re.M)
        assert body.count(before)==1 and body in src
        yield file,src.replace(body,body.replace(before,after))

def results():
    summary={}
    with open('mutation-survivors.tsv') as stream:
        known=Counter((r['file'],r['line']) for r in csv.DictReader(stream,delimiter='\t'))
    for file in P('join.list').read_text().splitlines()+['packet.lsrk','spelling.lsrk']:
        if file in ('rows.lsrk','flight_row.lsrk','reader_row.lsrk'): continue  # declarations only
        path=P('oracle',P(file).stem+'.tsv')
        with path.open() as stream:
            rows=list(csv.DictReader(stream,delimiter='\t'))
        assert rows and all(r['file']==file for r in rows)
        lines=P(file).read_text().splitlines()
        for row in rows:
            assert lines[int(row['line'])-1].strip()==row['source'].strip(),row
            if row['result']=='refused':continue
            key=(file,row['line'])
            assert row['result'].lower()=='survived' and known[key]>0,row
            known[key]-=1
        summary[file]=dict(compiler='335a4d4504eec71fe52b2eec6c4cfcbad0c7b039' if file in ('names.lsrk','covered.lsrk','cache.lsrk','routing.lsrk','navigation.lsrk','dialogs.lsrk','guards.lsrk','diagnostic.lsrk') else os.environ.get('K_PIN',os.getenv('LASER_PIN')),seeded=len(rows),refused=sum(r['result']=='refused' for r in rows),
            sha256=hashlib.sha256(P(file).read_bytes()).hexdigest())
    assert not +known
    return summary
