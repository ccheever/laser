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
