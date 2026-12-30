"""The bill split by what is billed, before and after the first right program, and what was written: thinking, programs, tests and tools, text."""
import sys, os, re, json
from effort import *
who={a.split("=",1)[0]:(a.split("=",1)[1].rsplit(":",1)[0],int(a.rsplit(":",1)[1])) for a in sys.argv[1:]}      # split.py NAME=TRANSCRIPT:CALL …, and CALL is the one after which the first program was right
print(f"{'':7}{'phase':>8}{'calls':>7}{'$ all':>8}{'$ out':>8}{'$ new in':>9}{'$ carry':>8} | tokens written: {'think':>7}{'program':>8}{'tests+tools':>12}{'other':>7}")
S={}
for k,(i,first) in who.items():
    calls,res=load(i)
    for phase,part in (("to right",calls[:first+1]),("after",calls[first+1:])):
        a=dict(out=0,new=0,carry=0,think=0,prog=0,test=0,other=0,calls=len(part))
        for x in part:
            u=x["use"]; o=u.get("output_tokens",0)
            a["out"]+=o*OUT; a["new"]+=u.get("cache_creation_input_tokens",0)*WRITE+u.get("input_tokens",0)*IN; a["carry"]+=u.get("cache_read_input_tokens",0)*READ
            seen=0
            for t in x["tools"]:
                c=t[2].get("command") or json.dumps(t[2]); n=tokens(json.dumps(t[2])); seen+=n
                if re.search(r"\.(lsrr?|rs)\b['\"]?\s*<<|cat > \S+\.(lsrr?|rs)|open\(['\"]\S+\.(lsrr?|rs)|perl -|sed -i",c) or t[1] in("Edit","Write") and re.search(r"\.(lsrr?|rs)\"",c): a["prog"]+=n
                elif len(c)>700: a["test"]+=n
                else: a["other"]+=n
            seen+=tokens("x"*x["text"]); a["other"]+=tokens("x"*x["text"]); a["think"]+=max(0,o-seen)
        a["all"]=a["out"]+a["new"]+a["carry"]; S.setdefault((k[0],phase),[]).append(a)
        print(f"{k:7}{phase:>8}{a['calls']:7}{a['all']:8.2f}{a['out']:8.2f}{a['new']:9.2f}{a['carry']:8.2f} | {'':15}{a['think']:8.0f}{a['prog']:8.0f}{a['test']:12.0f}{a['other']:7.0f}")
print()
for (k,p),v in S.items():
    m={x:sum(a[x] for a in v)/len(v) for x in v[0]}
    print(f"{'mean '+k:7}{p:>8}{m['calls']:7.0f}{m['all']:8.2f}{m['out']:8.2f}{m['new']:9.2f}{m['carry']:8.2f} | {'':15}{m['think']:8.0f}{m['prog']:8.0f}{m['test']:12.0f}{m['other']:7.0f}")
