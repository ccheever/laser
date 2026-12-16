"""Compare retained vectors and a freshly issued engine generation separately."""
from stock import *
import helpers
import replay as checks
from hashlib import sha256
import compiler_guard

checks.group=group
pack=checks.pack


def load(path):
    return [json.loads(s) for s in path.read_text().splitlines()]


def tab_args(index,meta):
    assert meta["kind"]=="OneShot"
    return dict(index=index,**{k:meta[k] for k in ("generation","owner","session","ticket")})


def vectors(rows=None):
    if rows is None:rows=load(here/"helpers.jsonl")
    index=0
    labels=iter(["Products","Search products","Saved products","Products","Product detail","Search products","Product detail"])
    for op,*args in rows:
        if op=="swift":
            mode,_,text,expected=args
            yield "navigation_extract",dict(source=text,mode=mode),pack([expected])
        elif op=="wake":
            raw,errors=args
            a,b=raw["walk"]
            def shown(record,word):
                return any(x["shown"] and x["text"]==word for x in record["labels"])
            words=[a["clockWakes"],b["clockWakes"],a["clockRevision"],a["quietWakeRevision"],b["clockRevision"]]
            bits=sum(1<<i for i,x in enumerate(words) if x is not None)
            numbers={k:(value or 0) for k,value in zip(["before","after","revision","quiet","published"],words)}
            text=json.dumps(raw,separators=(",",":"))
            yield "navigation_wakes",dict(hello=shown(a,"Model: hello"),cancel=shown(b,"Model: CANCEL"),
                                          present=bits,**numbers,raw=text),pack([*errors,""])
        elif op=="root":
            assert next(labels) in args[0]
        elif op=="observed":meta,=args
        elif op=="tab":
            yield "navigation_tab",tab_args(index,meta),pack([args[0]+"\n"])
            index+=1
        else:raise AssertionError(op)
    assert index==25 and not list(labels)


def controls():
    for mode,start,end in [
        (0,"#if NAVIGATION || ALERTS\n","\n#endif\nfinal class SessionView:"),
        (1,"    func clearDepartingLayers() {","\n  #else\n    @inline(__always) func clearDepartingLayers()"),
        (2,"  final class SceneContent: UIView {","\n#endif")]:
        for bad in ["",start,end+start,start+"\0"+end,start.encode()+b"\xff"+end.encode()]:
            yield "navigation_extract",dict(source=bad,mode=mode),None
    yield "navigation_extract",dict(source="",mode=3),None
    yield "navigation_extract",dict(source=start+end,mode=3),None
    yield "navigation_extract",dict(source="#if NAVIGATION || ALERTS\n\n#endif\nfinal class SessionView:",mode=0),pack(["import UIKit\n\n\n"])
    yield "navigation_wakes",dict(hello=True,cancel=True,present=27,before=0,after=2,
                                  revision=0,quiet=0,published=0,raw="{}"),pack(["the first wake must not publish: {}",""])
    for distance in (0,1,3):
        yield "navigation_wakes",dict(hello=True,cancel=True,present=31,before=0,after=distance,
                                      revision=0,quiet=0,published=1,raw="{}"),pack(["the deadlines must fire in separate wakes: {}",""])
    for index in [25,4294967295]:
        yield "navigation_tab",dict(index=index,generation=1,owner=1,session=1,ticket=1),None
    for bad in [b"\0",b"\xff"]:
        yield "navigation_wakes",dict(hello=True,cancel=True,present=31,before=1,after=3,revision=1,quiet=1,published=2,raw=bad),None


def main():
    pin=compiler_guard.identity()
    saved=list(vectors())
    if "build" not in sys.argv:
        helpers.harvest()
        actual=list(vectors(load(work/"nav-helpers.jsonl")))
        assert len(actual)==len(saved)
        for (name,args,want),(old,inputs,expected) in zip(actual,saved):
            assert name==old
            if name!="navigation_tab":
                assert args==inputs and want==expected
                continue
            before,after=inputs["generation"],args["generation"]
            assert dict(inputs,generation=after)==args
            assert expected.replace(f'"generation":{before},'.encode(),f'"generation":{after},'.encode())==want
        checks.consume(actual)
    else:checks.consume(saved)
    extra=list(controls())
    checks.replay(saved+extra)
    compiler_guard.verify(pin)
    result=dict(**pin,cases=len(saved),controls=len(extra),source=sha256(checks.source().encode()).hexdigest(),
                vectors=sha256((here/"helpers.jsonl").read_bytes()).hexdigest())
    (work/"nav-helper-results.json").write_text(json.dumps(result,indent=2)+"\n")
    print(len(saved),len(extra),flush=True)


if __name__=="__main__":main()
