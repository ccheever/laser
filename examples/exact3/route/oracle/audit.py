from tables import row
from navigation import step


def audit(case):
    home = row("home", "/", tab=True)
    fallback = dict(routes=[home, dict(row("nf", "/:x"), notfound=True), row("leaf", "/leaf/:id", 0)])
    for op in ("match", "chain"):
        for arg in ("/zzz", "/a/b/c"):
            case(dict(op=op, table=fallback, arg=arg))
    entry = dict(name="home", url="/", tab="home", id=0, params={"id": ""})
    router = dict(tab="home", tabs=[dict(name="home", stack=[entry])], next=1)
    for verb in ("push", "go"):
        case(dict(op="run", table=fallback, router=router, steps=[step(verb, "/zzz")]))
    raw = dict(routes=[home] + [row(k, p, 0) for k, p in zip("rstuv",
                       ("/a/../b", "/c/./d", "//e", "f/g", "/h/"))])
    for op in ("match", "pattern", "chain"):
        case(dict(op=op, table=raw, arg="/b"))
    colon = dict(routes=[home, row("any", "/:x", 0), row("p", "/a:b", 0), row("c", "/a:b/c", 2)])
    case(dict(op="chain", table=colon, arg="/a:b/c"))
    for table in (fallback, raw, colon):
        case(dict(op="check", table=table))
    case(dict(op="indices", table=raw, arg=["/b"]))


def boundaries(case, scratch):
    import json
    import subprocess
    home = row("home", "/", tab=True)
    for c in "09AZaz$_-{}()\\#?+:* %~,.@[\x1f\x7f":
        for prefix in ("/a", "/:a", "/:"):
            case(dict(op="check", table=dict(routes=[home, row("p", prefix+c, 0)])))
    for parent in (1, 2, 2**64-1):
        case(dict(op="chain", table=dict(routes=[home, row("a", "/a", parent)]), arg="/a"))
    case(dict(op="match", table=dict(routes=[home, row("x", "/:x/b", 0)]), arg="//b"))
    for prefix in ("A", "a", "_", "-", "0", "9", "Z", "z", "!", "~", "é", "%41", "a+"):
        case(dict(op="match", table=dict(routes=[home, row("p", "/"+prefix+"/../b", 0)]), arg="/b"))
    for x,w,offset,outlet in ((400,200,0,800),(400,20,10,2**32-1)):
        case(dict(op="rects", table=dict(routes=[]), dual=True, width=600, x=x, w=w,
                  offset=offset, outlet=outlet, specs=[260,None]))
    for width in (0,1,599,600,601,2**32-1):
        for dual in (False,True):
            for x,w in ((0,1),(1,0),(1,1),(400,199),(400,200),(width,0)):
                case(dict(op="scalars", width=width, minimum=600, dual=dual, x=x, w=w, separating=True))
    for n in (0,8,9,10,12,13,31,32,34,47,92,127,128,2047,2048,0xd7ff,0xe000,65535,65536,0x1f34a,0x10ffff):
        case(dict(op="canonical", arg="/"+chr(n)))
    for a in ("", ".", "..", "...", "/", "+", "%", "?", "🍊#"):
        case(dict(op="segment",arg=a))
    for k in ("","a","aa","é","🍊"):
        case(dict(op="slot",arg=["a","one","é","two"],name=k))
    t=dict(routes=[home,row("a","/a/:id",0),row("b","/a/:id/:slug",1),
                   row("tab","/tab",tab=True),row("nf","")])
    for op in ("name_refs","tab_refs","publish"):
        case(dict(op=op,table=t,indexed=True))
    for a in ("/a/1","/tab","/none","/a/1/two"):
        case(dict(op="lookup",table=t,pattern_index=True,arg=a))
    for a in ("/a/1?_context=/a/2","/a/1?_context=/none","/tab?_context=/","/missing?_context=/tab"):
        case(dict(op="chain",table=t,arg=a))
    case(dict(op="chain", table=dict(routes=[home,row("any","/:a",0),row("p","/p",0),
                                              row("c","/p/c",2)]),arg="/p/c"))
    def oracle(q):
        return json.loads(subprocess.check_output([scratch/"reference"],input=json.dumps(q).encode()+b"\n"))
    r=oracle(dict(op="run", table=t, steps=[step("launch","/a/1/two#hi")]))[0][0]
    for e in r["tabs"][0]["stack"]:
        case(dict(op="entry_location",arg=e))
    for arg in ("id","slug","x"):
        case(dict(op="borrow",table=t,router=r,arg=arg))
    project=dict(op="project",table=t,router=r,width=720,splits=[[0,300,700]],presentations=[0]*5,outlet=720)
    case(dict(project,op="layout",projected=oracle(project)[0]))
    # Unchecked callers deliberately bypass Table::check.
    for op,arg in (("match","/f/g"),("pattern","/f/g"),("match","/b")):
        case(dict(op=op,table=dict(routes=[home,row("p","f/g",0),row("q","/a/../b",0)]),arg=arg))
    odd=dict(routes=[home,dict(row("nf","/:x"),notfound=True,tab=True),row("leaf","/leaf/:id",0)])
    case(dict(op="chain",table=odd,arg="/leaf/7?_context=/unknown"))
    case(dict(op="pattern",table=odd,arg="/zzz"))
    case(dict(op="run",table=odd,steps=[step("launch","/")]))
    case(dict(op="run",table=t,steps=[step("launch","/tab"),step("launch","/a/3")]))
    case(dict(op="name_refs",table=dict(routes=[home,row("p","/a:b/:foo",0),row("q",":q",0)])))
    # Collision and equality, a forward parent, a cycle, and a transitive missing key.
    for rows in ([row("a","/a",0),row("b","/g",0),row("c","/g",0)],
                 [row("a","/a",2),row("b","/b",0)],
                 [row("a","/a",2),row("b","/b",1)],
                 [row("a","/a",2),row("b","/b",3),row("c","/c/:id",0)]):
        case(dict(op="check",table=dict(routes=[home]+rows)))
    import copy
    case(dict(project,splits=[[0,240,800],[0,300,600]]))
    missing=copy.deepcopy(r)
    missing["tabs"][0]["stack"][0]["name"]="absent"
    case(dict(project,router=missing))
    case(dict(project,splits=[[2,280,0]],placeholder=False))
    rows=oracle(project)[0]
    rows[0][4]=2
    rows[1][4]=0
    rows[2][4]=0
    case(dict(project,op="layout",projected=rows))
    more=copy.deepcopy(r)
    for i in range(2):
        more["tabs"][0]["stack"].append(dict(more["tabs"][0]["stack"][-1],id=10+i,name="extra"+str(i)))
    deep=dict(routes=t["routes"]+[row("extra0","/extra0",2),row("extra1","/extra1",5)])
    case(dict(project,table=deep,router=more,splits=[[i,50,0] for i in range(7)]))
    case(dict(project,table=dict(routes=t["routes"]+[row("a","/other",0)])))
    for seq in ("%C2%80","%C2%7F","%C2%C0","%DF%BF","%E0%9F%80","%ED%A0%80",
                "%F0%90%80%80","%F0%90%7F","%F4%8F%BF%BF","%F4%90%80%80","%F5%80%80%80"):
        case(dict(op="fragment_id",arg=seq))
        case(dict(op="search",arg="/?a="+seq,name="a"))
    for a in ("", " ", "HTTP://example.com/path", "HTTPS://example.com/path"):
        case(dict(op="location",arg=a))
    case(dict(op="publish", table=odd, checked=True))
    case(dict(op="names",table=dict(routes=[home,row("p",":q",0)])))
    case(dict(op="check",table=dict(routes=[home,row("p","/lit/:x",0),row("q","/lit/:y",0)])))
    # Layout scans past closed specifications, projection uses the first.
    visits=oracle(project)[0]
    case(dict(project, op="layout", projected=visits, splits=[[0,100,900],[0,210,600]]))
    case(dict(project, splits=[[2,100,900],[2,210,600]], placeholder=True))
    case(dict(project, router=dict(r,tab="tab")))
    case(dict(op="insert",arg=[],name="",value="empty key"))
    # Row 1 reaches 2 -> 3 -> 2 without ever revisiting itself.
    case(dict(op="check", table=dict(routes=[home, row("a", "/a", 2),
                                             row("b", "/b", 3), row("c", "/c", 2)])),
         dict(code="route-parent-param", route=1, message="invalid or cyclic parent of a"))

    # PatternIndex::lookup canonicalizes the full pattern before indexing.
    for pattern, paths in (("/x/../a", ("/a", "/x/../a")), ("//../~", ("/~", "//../~", "/../~")),
                           ("//../a", ("/a", "//../a"))):
        table = dict(routes=[home, row("r0", pattern, 0)])
        for path in paths:
            case(dict(op="lookup", table=table, arg=path), 1)
        case(dict(op="lookup", table=table, arg="/absent"), None)
    # Equal hash slots force probing past a different literal before the duplicate.
    for tail in ("/ac", "/ad"):
        routes = [home] + [row("r"+str(i),p,0) for i,p in enumerate(("/da","/ac","/a",tail))]
        error = dict(code="route-shadowed", route=4, message="an earlier pattern fully shadows r3")
        case(dict(op="check",table=dict(routes=routes)), error if tail=="/ac" else None)
    nested = []
    for _ in range(125):
        nested = [nested]
    case(dict(op="canonical",arg="/a",x=nested), "/a")
