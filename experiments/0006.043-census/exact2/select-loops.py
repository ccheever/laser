#!/usr/bin/env python3
"""Candidate discovery only. Manually audit every selected source span before freezing."""
import collections, gzip, json, re
from pathlib import Path
import summarize as S
OUT=Path(__file__).resolve().parent

def mask_rust(text):
    # Retain byte/character offsets and newlines while hiding comments and literals.
    pattern=r'//[^\n]*|/\*(?:[^*]|\*(?!/))*\*/|r(?P<h>\#*)".*?"(?P=h)|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])\''
    return re.sub(pattern,lambda m:re.sub(r'[^\n]',' ',m.group()),text,flags=re.S)

def spans(file):
    text=(S.ROOT/file).read_text(); code=mask_rust(text)
    toks=list(re.finditer(r'[A-Za-z_][A-Za-z_0-9]*|[^\s]',code))
    pairs={}; stack=[]
    for i,t in enumerate(toks):
        if t.group() in '([{':stack.append(i)
        elif t.group() in ')]}':
            if stack and toks[stack[-1]].group()=='({['[')}]'.index(t.group())]:
                j=stack.pop(); pairs[j]=i
    line=lambda at:text.count('\n',0,at)+1
    result=[]
    for i,t in enumerate(toks):
        word=t.group(); j=i+1
        if word in ['for','while','loop']:
            if word=='for' and toks[j].group()=='<':continue
            start=j
            while j<len(toks):
                if toks[j].group()=='{' and j in pairs:break
                if toks[j].group() in '([' and j in pairs:j=pairs[j]
                elif toks[j].group() in [';', '}']:break
                j+=1
            if j<len(toks) and toks[j].group()=='{' and j in pairs:
                if word=='for' and not any(x.group()=='in' for x in toks[start:j]):continue
                result.append({'file':file,'start':line(t.start()),'end':line(toks[pairs[j]].end()),'kind':word,'text':text[t.start():toks[j].end()].strip().replace('\n',' ')[:180]})
        elif word in ['map','filter','find','position','any','all','fold','for_each','filter_map','flat_map','find_map','take_while','rposition','extend','retain','sort_by','sort_by_key'] and i>0 and toks[i-1].group()=='.' and j<len(toks) and toks[j].group()=='(' and j in pairs:
            end=pairs[j]
            while end+3<len(toks) and toks[end+1].group()=='.' and toks[end+3].group()=='(' and end+3 in pairs:
                end=pairs[end+3]
            result.append({'file':file,'start':line(t.start()),'end':line(toks[end].end()),'kind':'iterator '+word,'text':text[t.start():toks[end].end()].strip().replace('\n',' ')[:180]})
    return result

def load(name):
    p=json.load(gzip.open(S.ROOT/('census-'+S.NAMES[name]+'.json.gz')))
    fs=json.load(gzip.open(S.OUT/(name+'.frames.json.gz')))
    ts=[t for t in p['threads'] if t['samples']['length']]
    return list(zip(ts,[f['frames'] for f in fs]))

def main():
    data={name:load(name) for name in S.NAMES}
    files=set()
    for threads in data.values():
        for t,frames in threads:
            for fs in frames:
                for fn,file,line in fs:
                    if S.category(fn,file)=='first-party' and line>0:files.add(S.short(file))
    candidates=[]
    for file in sorted(files):
        if (S.ROOT/file).is_file():candidates+=spans(file)
    index=collections.defaultdict(list)
    for i,c in enumerate(candidates):
        for line in range(c['start'],c['end']+1):index[c['file'],line].append(i)
    # Explicit map/collect source span: collect owns the optimized loop PC.
    candidates.append({'file':'kernel/src/kernel.rs','start':276,'end':280,'kind':'iterator map/collect','text':'children(self.slot).iter().map(local_id).collect()'})
    # Rebuild the index for the manual span too.
    index=collections.defaultdict(list)
    for i,c in enumerate(candidates):
        for line in range(c['start'],c['end']+1):index[c['file'],line].append(i)
    totals={}; counts={}
    for name,threads in data.items():
        incl=collections.Counter(); direct=collections.Counter(); total=0;fp=0
        for cpu,physical in S.samples(threads):
            total+=cpu; seen=set(); own=set()
            for frames in physical:
                for fn,file,line in frames:
                    if S.category(fn,file)=='first-party':
                        seen.update(index.get((S.short(file),line),[]))
            for fn,file,line in physical[0]:
                if S.category(fn,file)=='first-party':
                    matches=index.get((S.short(file),line),[])
                    if matches:
                        own.add(min(matches,key=lambda i:candidates[i]['end']-candidates[i]['start']))
                    break
            if any(S.category(fn,file)=='first-party' for fn,file,line in physical[0]):fp+=cpu
            for i in seen:incl[i]+=cpu
            for i in own:direct[i]+=cpu
        totals[name]={'cpu_us':total,'direct_first_party_us':fp}
        counts[name]={'inclusive':incl,'self':direct}
    for i,c in enumerate(candidates):
        c['workloads']={name:{'inclusive_us':v['inclusive'][i],'self_us':v['self'][i],
            'inclusive_pct':100*v['inclusive'][i]/totals[name]['cpu_us'],'self_pct':100*v['self'][i]/totals[name]['cpu_us']} for name,v in counts.items() if v['inclusive'][i]}
        c['largest_pct']=max((w['inclusive_pct'] for w in c['workloads'].values()),default=0)
        c['largest_self_pct']=max((w['self_pct'] for w in c['workloads'].values()),default=0)
    candidates=sorted((c for c in candidates if c['largest_pct']>=1),key=lambda c:-c['largest_self_pct'])
    (OUT/'loop-candidates.json').write_text(json.dumps(candidates,indent=2)+'\n')
    for i,c in enumerate(candidates[:70]):
        print(i+1,round(c['largest_self_pct'],2),round(c['largest_pct'],2),c['file'],c['start'],c['end'],c['text'])
    print('total candidates >=1%',len(candidates))

if __name__=='__main__':main()
