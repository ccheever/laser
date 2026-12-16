from check import work,run,P,shutil,json,env
from statistics import median
import subprocess,random,re,sys
def measure():
    shutil.copy('oracle/bench.rs',work)
    run('rustc','--edition=2021','-O','bench.rs','-L','.','-lstatic=publication','-o','bench')
    run('./walk_main','prepare')
    paired('bench','mixed owned URL schemes','benchmark.json')
    paired('walk_main','warm directory bytes, 96 files in 10 directories','walk-benchmark.json')

def paired(program,name,file):
    data=[]
    for j in range(16):
        row={}
        for i in ([0,1,2] if j%2 else [2,1,0]) if j%4<2 else ([1,0,2] if j%2 else [2,0,1]):
            mac=sys.platform=='darwin'
            p=subprocess.run(['/usr/bin/time',*(['-l'] if mac else ['-f','%M']),'./'+program,str(i)],cwd=work,text=True,capture_output=True,check=True)
            rss=int(re.search(r'(\d+)\s+maximum resident',p.stderr)[1]) if mac else int(p.stderr)*1024
            row[['rust','k','control'][i]]=[float(p.stdout),rss]
        if j: data.append(row)
    result={'name':name,'units':['ns/call','peak RSS bytes'],'pairs':data}
    for key in ('rust','k','control'):
        result[key]=[median(r[key][j] for r in data) for j in range(2)]
        changes=[100*(r[key][0]/r['rust'][0]-1) for r in data]
        rng=random.Random(41)
        b=sorted(median(rng.choices(changes,k=len(data))) for _ in range(10000))
        result[key+'_percent']=[median(changes),b[249],b[9749]]
    s=json.dumps(result,indent=2)
    print(s)
    P(file).write_text(s+'\n')
