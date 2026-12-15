from copy import deepcopy
import json
import subprocess
from tables import row
from navigation import step


def projection(S,case,rng):
    notes=dict(routes=[row("notes","/",tab=True),row("note","/notes/:id",0),row("newNote","/compose",0),row("settings","/settings",tab=True)])
    folders=dict(routes=[row("folders","/",tab=True),row("folder","/f/:fid",0),row("note","/f/:fid/n/:id",1),row("compose","/compose",0)])
    paths=[]
    def route(t, *steps):
        q=dict(op="run",table=t,steps=steps)
        case(q)
        paths.append(q)
        return len(paths)-1
    start=step("launch","/notes/1")
    route(notes,start,step("reset","/unknown"),step("reset","/settings"))
    route(notes,step("launch","/notes/1?edit=false"),step("replace_entity","/notes/1?edit=true#body",queries=[]),
          step("replace_entity","/notes/1?edit=false",queries=["edit"]),step("replace_entity","/notes/2",queries=[]))
    route(notes,step("launch_rooted","/notes/1"),step("replace_entity","/notes/2",queries=[]),step("replace_entity","/compose",queries=[]))
    modal=route(notes,start,step("push","/compose"),step("push","/notes/2"))
    sheet=route(notes,step("launch_rooted","/compose"))
    compact=route(notes,step("launch","/"),step("push","/compose"))
    route(notes,step("launch","/notes/42?_context=%2Fsettings"))
    for last in [step("back"),step("dismiss_group",3),step("dismiss",presentations=[0,0,1,0],width=390)]:
        route(notes,step("launch","/"),step("push","/notes/1"),step("push","/compose"),step("push","/notes/2"),last)
    deep=route(folders,step("launch","/f/1/n/2"))
    sib=route(folders,step("launch","/f/1"),step("push","/f/2"))
    overlay=route(folders,step("launch","/f/1/n/2"),step("push","/compose"))
    root=route(folders,step("launch_rooted","/f/1/n/2"))
    valid=route(notes,step("launch","/notes/2"))
    data="".join(json.dumps(q)+"\n" for q in paths)
    states=[json.loads(line)[-1][0] for line in subprocess.check_output([S/"reference"],input=data.encode()).splitlines()]
    for field,v in [("ok",0),("next",2),("id",0),("name","settings"),("url","notes/2"),("url","/missing"),
                    ("tab","unknown"),("tabs",[]),("next",2**53-1),("empty",0),("duplicate",0)]:
        r=deepcopy(states[valid])
        if field in ("next","tab","tabs"): r[field]=v
        elif field=="duplicate":r["tabs"].append(deepcopy(r["tabs"][1]))
        elif field=="empty":r["tabs"][1]["stack"]=[]
        elif field!="ok":r["tabs"][0]["stack"][1][field]=v
        case(dict(op="validate",table=notes,router=r))
    for i in (modal,sheet,compact,deep,sib,overlay,root,valid):
        t=paths[i]["table"]
        ps=[0,0,1,0] if t is notes else [0,0,0,1]
        splits=[] if t is notes else [[0,240,600],[1,300,960]]
        if i==compact:ps[2]=3
        if i==sib:splits=splits[:1]
        for width,dual in [(390,False),(599,False),(600,False),(720,False),(1024,False),(560,True)]:
            case(dict(op="project",table=t,router=states[i],width=width,dual=dual,splits=splits,presentations=ps,
                      x=200,w=8,placeholder=True,outlet=width))
    for _ in range(120):
        i=rng.randrange(len(paths))
        case(dict(op="project",table=paths[i]["table"],router=states[i],width=rng.randrange(1200),
                  dual=rng.choice([True,False]),splits=[[j,rng.randrange(640),rng.randrange(1000)] for j in range(4)],
                  presentations=[rng.randrange(4) for _ in range(4)],x=80,w=2,rtl=bool(i%2),placeholder=True,outlet=800))
    def rect(width,x,w,specs,rtl=False,offset=0,sep=False):
        case(dict(op="rects",table={"routes":[]},width=width,dual=True,x=x,w=w,specs=specs,rtl=rtl,
                  offset=offset,outlet=width-offset,separating=sep))
    for x,w in [(0,0),(780,32)]:rect(800,x,w,[260,None])
    for rtl in [True,False]:rect(860,400,32,[260,None],rtl)
    rect(860,400,32,[240,300,None])
    rect(860,400,32,[240,None],offset=60)
    for sep in [True,False]:rect(900,450,0,[240,None],sep=sep)
    for _ in range(100):
        width=rng.choice([0,1,2,600,2**32-1,rng.randrange(1200)])
        rect(width,rng.randrange(500),rng.randrange(200),[rng.choice([None,0,240,2**32-1]) for _ in range(rng.randrange(5))],rng.choice([True,False]))
