import json
from pathlib import Path
def select(path):
    unique={}
    for line in Path(path).open():
        op,f,id,s,x,m,result=json.loads(line)
        key=(op,f,id,x,str(m),str(result) if 'Err' in result else '')
        if op not in (5,17) or len(s)<1024: key+=(s,)
        if key not in unique or (len(line),line)<(len(unique[key]),unique[key]): unique[key]=line
    return ''.join(sorted(set(unique.values())))
