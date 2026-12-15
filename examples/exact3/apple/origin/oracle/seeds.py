"""Each copy changes one function. Replay the same cases against each copy."""
import csv, re
from pathlib import Path

SEEDS=[
    ("begin","if not loaded","if loaded"),
    ("path","dst[pos+1]=191","dst[pos+1]=190"),
    ('boot','offset+elapsed','offset-elapsed'),
    ('bracket','span>1.0','span>10.0'),
    ('wall','-elapsed','+elapsed'),
    ('zone','/60.0','/6.0'),
    ('local','<=','<'),
    ('open','not supplied','supplied'),
    ('live','+elapsed','-elapsed'),
    ('product','0x12801','0x10801'),
    ('registry','action:,','action: 0,'),
    ('account','return 3','return 2'),
    ('start','clock.wake==archive','clock.wake!=archive'),
    ('draw','status==0','status!=0'),
    ('entry','request|6','request|2'),
    ('collection','return 8','return 7'),
    ('partition','first: false','first: true'),
    ('directory','return 2','return 1'),
    ('directory_result','return 5','return 4'),
    ('attempt','if phase==2','if phase==1'),
    ('remaining','1000000000','1000000'),
    ('message','dst[pos+1]=191','dst[pos+1]=190'),
    ('retry','if busy','if not busy'),
    ('read','base_validate(bytes)','as_u64(bytes.len)'),
    ('scheme','url[i]==47','url[i]==46'),
    ('held','r.generation==generation','r.generation!=generation'),
    ('push','data.push(payload[i])','data.push(0)'),
    ('pop','head+=1','head+=2'),
    ('clear','head=0','head=1'),
    ('route','tag==3','tag==2'),
    ('elapsed','now-zero','now+zero'),
    ('deadline','base+due','base-due'),
    ('base','zero-offset','zero+offset'),
    ('leeway','/10.0','/100.0'),
    ('due','<=','<'),
    ('drain','4+state[1]','4-state[1]'),
    ('arrive','not clocked','clocked'),
    ('verdict','value==EA_IDLE','value==3'),
    ('session','return 3','return 2'),
    ('image','count>arena','count>=arena'),
    ('images','if count==0','if count!=0'),
    ('native','kind<40','kind<=40'),
    ('dialog','action==1','action==2')
]

def variants(src,tests):
    # Reuse every direct caller among the tests. Only the named binding changes.
    result=[src]
    for id,(name,old,new) in enumerate(SEEDS):
        key='ao_'+name
        fn=re.search(r'^(?:pub )?fn '+key+r'\b.*(?:\n[\t ].*)*',src,re.M).group()
        assert fn.count(old)==1,(fn,old)
        altered=fn.replace(old,new).replace(key,f'ao_mut_{id}')
        result.append(altered)
        for test in re.findall(r'^pub fn test_ao_\w+.*(?:\n[\t ].*)*',tests,re.M):
            if key+'(' not in test: continue
            result.append(test.replace(key+'(',f'ao_mut_{id}(').replace('test_ao_',f'test_ao_fault{id}_'))
    return '\n'.join(result)

def check(src,tests,test,report):
    failures=test(variants(src,tests),True)
    seen={int(re.search(r'fault(\d+)_',x['test']).group(1)) for x in failures}
    missed=[name for i,(name,_,_) in enumerate(SEEDS) if i not in seen]
    assert not missed,missed
    report['seeds']={'refused':len(seen),'failures':len(failures)}
    with Path('mutation-sweep.tsv').open() as f:
        table=list(csv.DictReader(f,delimiter='\t'))
    for row in table:
        line=Path(row['file']).read_text().splitlines()[int(row['line'])-1].strip()
        assert row['result']=='refused' and row['source'].strip()==line,(line,row)
    report['previous_kmutate']={'seeded':len(table),'refused':len(table),
        'files':sorted({r['file'] for r in table}),'command':'oracle/mutate.sh'}
