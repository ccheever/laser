"""Each fault is introduced alone and must cause a runnable test to disagree."""
from pathlib import Path
from check import layout, join, test

PARTS = {'geometry':['fields','cursor','number'], 'ranges':['fields','cursor','text'],
         'pages':['fields','cursor','text','radix','pull'], 'scroll':['text','radix','pull'],
         'measurements':[]}


def source(group):
    module={'pages':'box_page','scroll':'scroll_hosts'}.get(group,group)
    paths=['vendor/base/'+n+'.lsrk' for n in PARTS[group]]
    paths+=['shared.lsrk','frames/'+module+'.lsrk']
    return (layout() if group in ('scroll','measurements') else '')+join(paths)


# Choose well-typed faults so compiler refusals do not satisfy this gate.
FAULTS = {
    'geometry':[
        ('unpublished','want[p+14]==0','want[p+14]!=0'),
        ('work','q.comparisons+=1','q.comparisons+=2'),
        ('edge order','edge: 6, want:', 'edge: 7, want:'),
        ('presence','edge: 5, a: w','edge: 4, a: w'),
        ('format','b" -"', 'b" ?"'),
        ('constructor','row[0]=3','row[0]=1'),
    ],
    'ranges':[
        ('legacy split','seed<6000','seed<6001'),
        ('ordered seeds','set_id:)+as_u64(i%500)','set_id:)+as_u64(i%500)+1'),
        ('names','b"held-out"','b"held-out!"'),
        ('selection','size==as_i64(name.len)','size!=as_i64(name.len)'),
        ('diagnostic','b"Unknown corpus "', 'b"Missing corpus "'),
        ('path','dst[at]=47','dst[at]=46'),
    ],
    'pages':[
        ('template','margin:0','margin:1'),
        ('status','not success: return 4','not success: return 5'),
        ('sign','state[5]<2147483648','state[5]<=2147483648'),
        ('row width','as_i64(used/6)','as_i64(used/7)'),
    ],
    'scroll':[
        ('pair','pair.second<<8','pair.second<<7'),
        ('initial','if current and (v>>8)','if not current and (v>>8)'),
        ('round','extent+%32','extent+%31'),
        ('freeze','if frozen[i]!=0 and measured','if frozen[i]==0 and measured'),
        ('direction','sides[1-direction]','sides[direction]'),
        ('observation','13,11','13,12'),
    ],
    'measurements':[
        ('layout completion','if not finished or','if finished or'),
        ('absent slot','if slots[start]==0','if slots[start]==1'),
        ('equality','data[i]: return false','data[i]: return true'),
    ]
}


def challenge(suites):
    suites={**suites,'measurements':Path('oracle/measurements.lsrk').read_text()}
    result={}
    for group,faults in FAULTS.items():
        prod=source(group).split('owner LcMeasurements:')[0]
        suite=suites[group]
        count=suite.count('pub fn test_')
        print('unchanged',group,flush=True)
        test(prod+'\n'+suite,count)
        for name,old,new in faults:
            assert old in prod, (name,old)
            print('fault',group,name,flush=True)
            code=prod.replace(old,new,1)
            score=test(code+'\n'+suite,count,True)
            result[group+'/'+name]=dict(was=old,became=new,failed=score['failed'],total=count)
    return result
