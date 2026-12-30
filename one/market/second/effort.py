"""Where the money of an author goes. effort.py TRANSCRIPT ...   A token costs when it is written, and again each time it is read."""
import json,sys,os,re,collections
IN,OUT,READ,WRITE=4e-6,20e-6,.2e-6,5e-6
def load(f):
    calls,order,res={},[],{}
    for line in open(f,errors="replace"):
        try:o=json.loads(line)
        except ValueError: continue
        if o.get("type") not in("assistant","user"): continue
        m=o.get("message") or {}; c=m.get("content")
        if o["type"]=="assistant":
            k=m.get("id")
            if k not in calls: calls[k]={"think":0,"text":0,"tools":[],"use":{}}; order.append(k)
            x=calls[k]; x["use"]=m.get("usage") or x["use"]
            for b in c if isinstance(c,list) else []:
                if b.get("type")=="thinking": x["think"]+=len(b.get("thinking") or "")
                if b.get("type")=="text": x["text"]+=len(b["text"])
                if b.get("type")=="tool_use" and all(t[0]!=b["id"] for t in x["tools"]): x["tools"].append((b["id"],b["name"],b["input"]))
        elif isinstance(c,list):
            for b in c:
                if b.get("type")=="tool_result":
                    t=b.get("content"); t=t if isinstance(t,str) else "".join(y.get("text","") for y in t if isinstance(y,dict)) if t else ""
                    res[b["tool_use_id"]]=(t,bool(b.get("is_error")))
    return [calls[k] for k in order],res
def kind(cmd,out,err):
    """What a call was for, by what it runs and what came back."""
    c=cmd
    if re.search(r"(README|guide/|std/|examples/)",c) and not re.search(r"laser\.py|cat >|open\(",c): return "read the guide and library"
    if re.search(r"SPEC\.md|TASK\.md",c) and not re.search(r"cat >|<<",c): return "read the task"
    if re.search(r"laser\.py (stops|check|ask|same|doubt|safety)",c): return "ask the prover and laws"
    if re.search(r"prof|sample |bench|speed|clock|loads|\btime\b|laser\.py (show|time|where)|otool|objdump|perf|uptime",c): return "make it fast"
    if re.search(r"fuzz|ref\.py|reference|test|check|model",c): return "test"
    return "write and build"
def tokens(s): return len(s)/3.3
def study(f):
    calls,res=load(f); n=len(calls); cost=collections.Counter(); out=collections.Counter(); fails=0; failcost=0; total=0; think_all=0
    for i,x in enumerate(calls):
        u=x["use"]; o=u.get("output_tokens",0); w=u.get("cache_creation_input_tokens",0); r=u.get("cache_read_input_tokens",0); inp=u.get("input_tokens",0)
        total+=inp*IN+o*OUT+w*WRITE+r*READ
        seen=sum(tokens(json.dumps(t[2])) for t in x["tools"])+tokens("x"*x["text"]); think=max(0,o-seen); think_all+=think
        ks=[]
        for t in x["tools"]:
            text,err=res.get(t[0],("",False)); cmd=t[2].get("command") or json.dumps(t[2])
            k=kind(cmd,text,err); ks.append(k); later=n-i-1
            cost[k]+=tokens(text)*(WRITE+READ*max(0,later-1)); out["read by "+k]+=tokens(text)
            bad=re.search(r"(?m)^\S*\.(lsrr?|rs):\d+: |^error(\[|:)|Exit code [12]\b",text) and re.search(r"laser\.py|rustc|build\.sh",cmd) and (err or re.search(r"(?m)^error|\.lsrr?:\d+: ",text))
            if bad: fails+=1; failcost+=o*OUT/len(x["tools"])
        for k in ks or ["write and build"]:
            cost[k]+=o*(OUT+READ*(n-i-1))/max(1,len(ks)); out["written for "+k]+=o/max(1,len(ks))
    cost["prompt and rest"]=total-sum(cost.values())
    return dict(calls=n,total=total,out=sum(x["use"].get("output_tokens",0) for x in calls),think=think_all,fails=fails,failcost=failcost,cost=cost,tok=out)
if __name__=="__main__":
    T=os.path.expanduser("~/.claude/projects/-Users-ccheever-projects-laser/aed3f51d-793c-415e-aa76-f3ef9a59feaf/subagents/agent-")
    who=dict(s1="a9130d09528eb4649",s2="a5a0c659e2a44c218",s3="a8ce955b08a4f5bb4",s4="a81b5e5d9e35ccb6d",rust1="abd181c76655c38eb",rust2="a25a6482582083fd0",rust3="a7e39314cc1fad08c",rust4="ae5f96d7df8e8a6c2")
    all_={k:study(T+v+".jsonl") for k,v in who.items()}
    keys=sorted({k for x in all_.values() for k in x["cost"]})
    print(f"{'':28}"+"".join(f"{k:>8}" for k in who)+"   S mean  Rust mean")
    def row(name,get,fmt="{:8.2f}"):
        v=[get(x) for x in all_.values()]; print(f"{name:28}"+"".join(fmt.format(y) for y in v)+"  "+fmt.format(sum(v[:4])/4)+"  "+fmt.format(sum(v[4:])/4))
    row("total $",lambda x:x["total"]); row("calls",lambda x:x["calls"],"{:8.0f}"); row("output tokens",lambda x:x["out"],"{:8.0f}"); row("of these thinking",lambda x:x["think"],"{:8.0f}"); row("refused builds",lambda x:x["fails"],"{:8.0f}"); row("$ output of refused",lambda x:x["failcost"])
    for k in keys: row("$ "+k,lambda x:x["cost"][k])
    for k in sorted({k for x in all_.values() for k in x["tok"]}): row(k[:28],lambda x:x["tok"][k],"{:8.0f}")
