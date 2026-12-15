from copy import deepcopy
from tables import row


def step(v,a="",**extras):
    return dict(verb=v,arg=a,**extras)


def navigation(c,case,rng):
    # Test bodies use the snapshots, including refusals, as fresh inputs
    # to each law. Preserve the independent starting state on every replay.
    assert len(c["laws"])==11 and all(l["statement"] for l in c["laws"])
    for seq in c["sequences"]:
        name=seq["table"]
        t=c["tables"][name]
        steps=[step(s["verb"],s.get("arg","")) for s in seq["steps"]]
        expected=[[s["expected"],s.get("refusal")] for s in seq["steps"]]
        for indexed in [False,True]:
            case(dict(op="run",table=t,steps=steps,indexed=indexed),expected)
        for r,_ in expected:
            def trace(*steps):
                case(dict(op="run",table=t,router=r,steps=steps))
            s=next(tab["stack"] for tab in r["tabs"] if tab["name"]==r["tab"])
            e=s[-1]
            top=e["url"]+("#"+e["fragment"] if e.get("fragment") else "")
            case(dict(op="read",table=t,router=r,arg=""))
            case(dict(op="validate",table=t,router=r),None)
            for tab in r["tabs"]:
                trace(step("select",tab["name"]),step("select",tab["name"]))
                for entry in tab["stack"]:
                    case(dict(op="match",table=t,arg=entry["url"]),dict(name=entry["name"],params=entry["params"]))
            trace(step("push",top))
            trace(step("go",top))
            trace(step("select",r["tab"]),step("back"))
            for url in c["law_locations"][name]:
                trace(step("push",url),step("back"))
                trace(step("open",url),step("open",url))
                trace(step("replace",url))
            for suffix in ("","#moves","#b%20c"):
                for verb in ("push","replace","go"):
                    trace(step(verb,e["url"]+suffix))
    for m in c["reads"]:
        seq=c["sequences"][m["sequence"]]
        r=seq["steps"][m["step"]]["expected"]
        case(dict(op="read",router=r,table=c["tables"][seq["table"]],arg=m["name"]))
    for m in c["paths"]:
        if m.get("expected") is not None:
            case(dict(op="run",table=c["tables"][m["table"]],steps=[step("launch","/"),step("push",m["expected"])]))
    messages=c["tables"]["messages"]
    case(dict(op="read",table=messages))
    for verb in ["open","push","replace","go","back"]:
        case(dict(op="run",table=messages,steps=[step(verb,"/absent")]))
    for n in [2**53-1,2**53-2]:
        r=dict(next=n,tab="inbox",tabs=[dict(name="inbox",stack=[
            dict(id=0,name="inbox",tab="inbox",url="/",params={"thread":""})])])
        for verb in ["push","open","go","reset","root"]:
            case(dict(op="run",table=messages,router=r,steps=[step(verb,"/t/5/details"),step("replace","/?draft=1")]))
    interview=c["tables"]["interview"]
    case(dict(op="run",table=interview,steps=[step("select","home")]))
    launch=step("launch_rooted","/prompt/7/write#draft")
    push=step("push","/people/ann")
    for tail in [[step("back")],[push,step("back")],[push,step("select","prompts")],
                 [step("select","settings")],[push,step("root","/settings"),step("root","/no/such")],
                 [push,step("select","home"),step("select","prompts"),step("open","/messages")]]:
        case(dict(op="run",table=interview,steps=[launch]+tail))
    for a in ["/prompt/7/write?draft=1","/prompt/8/write","/prompts"]:
        case(dict(op="run",table=interview,steps=[launch,step("replace",a)]))
    case(dict(op="run",table=c["tables"]["plain"],steps=[step("launch_rooted","/item/3"),step("root","/no/such")]))
    specific=dict(routes=[row("home","/"),row("new","/item/new",0),row("item","/item/:id",0),row("edit","/item/:id/edit",2)])
    for indexed in [False,True]:
        for url in ["/item/new/edit?draft=1","/item/7/edit"]:
            case(dict(op="run",table=specific,indexed=indexed,checked=True,steps=[step("launch",url),step("back")]))
    for i in range(60):
        name=rng.choice(list(c["tables"]))
        t=c["tables"][name]
        choices=c["law_locations"][name]+["/unknown","/","#frag","/?q=2","/t/5?_context=%2F"]
        steps=[step(rng.choice(["launch","launch_rooted"]),rng.choice(choices))]
        for j in range(18):
            v=rng.choice(["push","replace","replace_entity","go","open","select","back","reset","root","dismiss_group","dismiss"])
            a=rng.choice(choices)
            if v=="select": a=rng.choice([r["name"] for r in t["routes"]])
            if v=="dismiss_group": a=rng.randrange(14)
            steps.append(step(v,a,queries=["q"],width=rng.choice([599,600]),presentations=[rng.randrange(4) for _ in t["routes"]]))
        case(dict(op="run",table=t,steps=steps))
    scale=[]
    for tab in range(10):
        scale.append(row(f"Tab{tab}Root",f"/tab-{tab}" if tab else "/",tab=True))
        for child in range(1,20):
            scale.append(row(f"Tab{tab}Screen{child:02}",f"/tab-{tab}/screen-{child:02}",20*tab))
    t=dict(routes=scale)
    case(dict(op="check",table=t),None)
    case(dict(op="run",table=t,steps=[step("launch_rooted","/tab-4/screen-07"),step("root","/tab-9/screen-19")]))
    case(dict(op="run",table=t,steps=[step("launch_rooted","/tab-99/nonexistent")]))
