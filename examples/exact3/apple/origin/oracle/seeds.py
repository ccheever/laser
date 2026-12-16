"""Each copy changes one function. Replay the same cases against each copy."""
import csv, re
from pathlib import Path

SEEDS=[
    ("begin","if not loaded","if loaded"),
    ('window','0..<3','0..<2'),
    ("path","dst[pos+1]=191","dst[pos+1]=190"),
    ('offset','if present','if not present'),
    ('lend','if installed','if not installed'),
    ('time','not completed','completed'),
    ('diagnostic','clock reads','clock gives'),
    ('boot','offset+elapsed','offset-elapsed'),
    ('bracket','span>1.0','span>10.0'),
    ('wall','-elapsed','+elapsed'),
    ('zone','/60.0','/6.0'),
    ('local','<=','<'),
    ('open','not supplied','supplied'),
    ('live','+elapsed','-elapsed'),
    ('product','0x12801','0x10801'),
    ('registry','action:,','action: 0,'),
    # These calls used to cross the adapter separately. Challenge each
    # result inside the new K caller as well as the combined ABI.
    ('register','ao_registry(flags: snapshot.flags, action:)','snapshot.flags'),
    ('register','apple_links_install(action:, preferences: false)','0'),
    ('check_links','apple_links_scan(kinds:, ends:, text:)','0'),
    ('check_links','apple_links_origin(flags: snapshot.flags, lists: (mask&1)!=0, fetches:, mutations:, foreign: (mask&2)!=0, router:, resources:, answer:)','0'),
    ('bind','word|8','word|4'),
    ('style','return 4','return 3'),
    ('account','return 3','return 2'),
    ('start','clock.wake==archive','clock.wake!=archive'),
    ('draw','status==0','status!=0'),
    ('entry','request|6','request|2'),
    ('collection','return 8','return 7'),
    ('partition','first: false','first: true'),
    ('directory','return 2','return 1'),
    ('directory_result','return 5','return 4'),
    ('access','phase==1','phase==2'),
    ('signal','if measured','if not measured'),
    ('attempt','if phase==2','if phase==1'),
    ('remaining','1000000000','1000000'),
    ('remaining','*%','*'),
    ('remaining','+%','+'),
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
    ('accept','operation<=4','operation<4'),
    ('view','return 5','return 4'),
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

def sweep(path):
    def identity(r):
        return tuple(r[k] for k in ('file','line','was','became'))
    with Path('mutation-survivors.tsv').open() as f:
        same={identity(r):r['reason'] for r in csv.DictReader(f,delimiter='\t')}
    with Path(path).open() as f:
        table=list(csv.DictReader(f,delimiter='\t'))
    expected={p.name for p in Path('.').glob('*.lsrk') if p.name!='types.lsrk'}
    assert expected=={r['file'] for r in table}
    seen=set()
    for row in table:
        line=Path(row['file']).read_text().splitlines()[int(row['line'])-1].strip()
        assert row['source'].strip()==line,(line,row)
        if row['result']=='SURVIVED':
            assert same[identity(row)],row
            seen.add(identity(row))
        else:
            assert row['result']=='refused',row
    # Changing the implementation can change which faults kmutate samples.
    # Only counted survivors in this fresh run earn an equivalence exemption.
    assert seen==set(same)&{identity(row) for row in table}
    return {'seeded':len(table),'refused':sum(r['result']=='refused' for r in table),
            'equivalent':len(seen),'files':sorted(expected),'command':'oracle/mutate.sh'}

if __name__=='__main__':
    import sys
    print(sweep(sys.argv[1]))
