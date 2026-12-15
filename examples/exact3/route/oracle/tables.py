def row(name, pattern, parent=None, tab=False, domain=None):
    r = dict(name=name,pattern=pattern,parent=parent,tab=tab,notfound=not pattern)
    if domain is not None:
        r['allowed_values']=domain
    return r


def tables(c,case,rng):
    for name,t in c["tables"].items():
        case(dict(op="check",table=t),None)
        case(dict(op="names",table=t),c["param_names"][name])
        case(dict(op="tabs",table=t))
        for indexed in [False,True]:
            for r in t['routes']+[{'name':'absent'}]:
                case(dict(op="named",table=t,arg=r['name'],indexed=indexed))
    for m in c["matches"]:
        t=c["tables"][m["table"]]
        for indexed in [False,True]:
            for op in ("match","pattern"):
                expected=m["expected"]
                if op=="pattern" and expected and expected['name']=="notfound": expected=None
                case(dict(op=op,table=t,arg=m['location'],indexed=indexed),expected)
    for m in c["chains"]:
        case(dict(op="chain",table=c["tables"][m["table"]],arg=m["location"]),m["expected"])
    for m in c["paths"]:
        case(dict(op="path",table=c["tables"][m["table"]],name=m["name"],arg=m["params"]))
    for m in c["checks"]:
        case(dict(op="check",table=m["table"]))
    fallback=row("notfound","")
    plain=c["tables"]["plain"]["routes"]
    for name,args in [('missing',[]),('notfound',[]),('landing',['extra']),('item',[]),('edit',[]),
                      ('item',['a','b']),('archive',['2026']),('archive',['2026','é/a?b'])]+[('item',[s]) for s in ('','.','..')]:
        case(dict(op='path',name=name,arg=args,table=dict(routes=plain+[fallback])))
    for routes in [[],[fallback]]:
        case(dict(op='path',name='missing',arg=[],table=dict(routes=routes)))
    home=row("home","/",tab=True)
    pair=row("pair","/:a/:b",0,domain=["x","y"])
    article=[home,row("article","/articles/:slug",0,domain=["intro","guide-v2","café"]),
             row("empty","/empty/:slug",0,domain=[]),row("missing","")]
    pairs=[home,pair,row("literal_after","/x/z",0),row("catch_all","/:p/:q",0)]
    for routes,urls in [(article,["/articles/"+x for x in ["intro","guide-v2","caf%C3%A9","café",
                                                             "unlisted","caf%c3%a9"]]+["/empty/anything","/"]),
                        (pairs,["/x/y","/y/x","/x/x","/y/y","/x/z","/foo/bar"])]:
        t=dict(routes=routes)
        case(dict(op="check",table=t),None)
        case(dict(op="indices",table=t,arg=urls))
        for a in urls:
            for op in ("match","pattern"):
                for indexed in (False,True):
                    case(dict(op=op,table=t,arg=a,indexed=indexed))
    case(dict(op="check",table=dict(routes=[home,pair,row("dup","/x/y",0)])))
    for _ in range(70):
        rows=[home]
        for i in range(rng.randrange(1,8)):
            rows.append(row(str(i),rng.choice(["/x/:id","/:id/:b","/x/y","/z","/:a","/x/x"]),
                            0,domain=rng.choice([None,[],["x"],["y","x"],[".","","é"]])))
        t=dict(routes=rows)
        case(dict(op="check",table=t))
        case(dict(op="indices",table=t,arg=["/","/x/x","/x/y","/a/b","/x","/z","/x/","/é"]))
    prefix="/segment"*4096
    t=dict(routes=[row("home","/"),row("one",prefix+"/one"),row("two",prefix+"/two")])
    case(dict(op="check",table=t),None)
    case(dict(op="indices",table=t,arg=[prefix+"/one",prefix+"/two",prefix]))
