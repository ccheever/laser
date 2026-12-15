"""Seed single valid source changes. Only agreement across runnable failing arms counts."""
from check import test

FAULTS=[
    (0,'nested edge','padding=900','padding=899'),
    (1,'space remainder','extra=387','extra=386'),
    (2,'first height','if i>=12:', 'if i>=13:'),
    (3,'mixed direction','i: as_i32(index), d: 1','i: as_i32(index), d: 0'),
    (4,'atomic threshold','width+=atom+1','width+=atom+2'),
    (5,'empty margin','key: LCI_ML, value: 4)','key: LCI_ML, value: 5)'),
    (6,'trailing count','a: 1, b: 7, c: 31','a: 1, b: 7, c: 30'),
    (7,'offset','-17+40*(a-8)','-17+39*(a-8)'),
    (8,'pre-wrap width','font*64*6+31','font*64*6+32'),
    (9,'justify width','a: 3201','a: 3202'),
    (10,'break policy','b"BreakAll"','b"KeepAll"'),
    (11,'gap distribution','293*gaps','292*gaps'),
    (12,'negative margin','20-26*((k-14)/2)','20-25*((k-14)/2)'),
    (13,'continuation','let continues=j%2==1','let continues=j%2==0'),
    (14,'placed group','if k==8:\n\t\t\tlet _=lci_node', 'if k==9:\n\t\t\tlet _=lci_node'),
    (15,'mixed LTR','i: as_i32(index), d: 0','i: as_i32(index), d: 1'),
    (1,'short refusal','>dst.len: return -1','>dst.len: return -2'),
    (1,'last index','index<64:','index<63:'),
    (1,'font tag','LCI_FONT: i32=23','LCI_FONT: i32=24'),
    (1,'property order','w[pos]<key','w[pos]>key'),
]


def challenge(src,replay):
    results={}
    for group,name,old,new in FAULTS:
        assert old in src,(name,old)
        suite,count,_=replay([group])
        print('fault',name,flush=True)
        score=test(src.replace(old,new,1)+'\n'+suite,count,True)
        results[name]=dict(was=old,became=new,failed=score['failed'],total=count)
    return results
