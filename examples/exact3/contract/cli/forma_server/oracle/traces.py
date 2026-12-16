"""Preserve session identity, suffix counters and byte order across runs."""
import hashlib
import json
import re

def canonical(x):
    return json.dumps(x,ensure_ascii=False,separators=(',',':'),sort_keys=True)

def normalize(path):
    head,*records=map(json.loads,path.read_text().splitlines())
    sessions={}
    def session(match):
        sid=match[1]
        return 'inv-'+sessions.setdefault(sid,str(len(sessions)+1)+'-1')+'-'
    def clean(s):
        if isinstance(s,str):
            s=s.replace(head['tmp'],'/fixture')
            s=re.sub('-'+str(head['pid'])+r'(?=\D|$)','-PID',s)
            return re.sub(r'inv-(\d+-[a-f0-9]{12,})-(?=\d+)',session,s)
        if isinstance(s,list):
            return list(map(clean,s))
        if isinstance(s,dict):
            return {clean(k):clean(v) for k,v in s.items()}
        return s
    def clean_bytes(data):
        try:return list(clean(bytes(data).decode()).encode())
        except UnicodeDecodeError:return data
    for row in records:
        for key in ('data','stdout','stderr'):
            if key in row:row[key]=clean_bytes(row[key])
        yield clean(row)

def manifest(w,rows):
    lines=[]
    result=[]
    for group,name,key,status,count in rows:
        records=list(normalize(w/(key+'.jsonl')))
        assert not status and len(records)==count and records
        digest=hashlib.sha256(canonical(records).encode()).hexdigest()
        lines.append(f'{group}\t{name}\t{count}\t{digest}\n')
        result.extend(records)
    (w/'observed.tsv').write_text(''.join(lines))
    return result
