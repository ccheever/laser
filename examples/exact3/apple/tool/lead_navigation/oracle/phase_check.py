"""Replay walk inputs separately from unobserved UI and screenshot results."""
from hashlib import sha256
from stock import *
import phase
import replay
import compiler_guard

pack=replay.pack
replay.group=group
base_providers=replay.providers


def providers():
    text=base_providers()
    for file,names in [
        ("bars","at_forms_valid"),("products","at_forms_mode"),("journey","at_forms_quoted"),
        ("replace","at_forms_replace"),("walk","at_forms_steps at_forms_field_build")]:
        body=(root/"forms"/(file+".lsrk")).read_text()
        for name in names.split():
            if name in ("at_forms_replace","at_forms_steps","at_forms_field_build"):
                text+="@export_abi\n"
            text+=replay.selected(body,name)
    return text


def vectors():
    bundles=set()
    reads=[]
    for line in (here/"phase.jsonl").read_text().splitlines():
        op,*words=json.loads(line)
        if op=="case":continue
        if op=="anchor":
            source,anchor,attrs,result=words
            changed=anchor+" "+attrs
            want=pack(["ok",result]) if result is not None else pack(["error",f'seed anchor "column" matched {source.count(anchor)} times'])
            yield "forms_replace",dict(text=source,anchor=anchor,replacement=changed),want
        elif op=="read":
            reads.append(words)
        elif op=="oracle":
            cold,steps,states=words
            assert len(reads)==len(states)==len(steps)+1
            for (url,top,tabs),state in zip(reads,states):
                assert url==cold and len(top)==1 and top==state["texts"]
                yield "navigation_probe",dict(url=url,top=top[0],tab=tabs[0] if tabs else "",labels=len(tabs)),pack([cold,top[0],state["selected"]])
            reads=[]
        elif op=="control":
            yield "navigation_control",dict(name=words[0]),pack(words[1:])
        elif op=="shards":
            prefix,excluded,all_names,expected=words
            assert prefix.endswith(" -- ") and len(expected)==25
            yield "navigation_shards",dict(prefix=prefix[:-4],excluded=pack(excluded),names=pack(all_names)),pack([prefix,*expected])
        elif op=="appearance_plan":
            continue # Replayed separately against the selection provider.
        elif op=="build":
            dev,name,file,bundle=words
            assert bundle not in bundles
            bundles.add(bundle)
            yield "forms_field_build",dict(image=False,development=dev,name=name,file=file),pack(["app","development" if dev else "release",name,file])
        elif op=="appearance":
            cmd,argv=words
            assert argv[-1] in ("light","dark")
            yield "navigation_appearance",dict(id=argv[2],dark=argv[-1]=="dark"),pack([cmd,*argv])
        else:
            assert op=="walk"
            bundle,stamp,raw,argv,frames=words
            assert bundle in bundles
            steps=json.loads(raw)
            pairs=b"".join(pack([x for row in step.items() for x in row])+b"\0" for step in steps)
            yield "forms_steps",dict(pairs=pairs,count=len(steps)),pack([raw])
            extra=argv[8:]
            mode=0 if not extra else {"--paint-references":1,"--delay-paint-at":2,"--viewport-cover-work":3}[extra[0]]
            delay=int(extra[1]) if mode==2 else 0
            yield "navigation_phase",dict(cold=argv[5],seed=argv[7],capture=stamp,count=len(steps),mode=mode,delay=delay),pack(argv)
            assert len(frames)==len(steps)+1
            for index,paths in enumerate(frames):
                yield "navigation_frame",dict(capture=stamp,index=index,count=len(steps)),pack(paths)


    assert not reads


def controls():
    for name,want in [("First","tab-first"),("two words more","two-words more"),(" ","-"),("First x","First-x"),("Second x","Second-x")]:
        yield "navigation_control",dict(name=name),pack([want])
    for name in ["","unknown",b"\xff","bad\0word"]:
        yield "navigation_control",dict(name=name),None
    for tab,n in [("second",2),("second",0),("seconds",1),("third!",1)]:
        yield "navigation_probe",dict(url="/",top="view",tab=tab,labels=n),pack(["/","view","First"])
    for key in ["url","top","tab"]:
        for bad in [b"\0",b"\xff"]:
            yield "navigation_probe",dict(dict(url="/",top="view",tab="second",labels=1),**{key:bad}),None
    for names,excluded in [(["a","b","a"],[]),(["ab","a"],["a"]),(["a","ab"],["ab"]),(["b","c","a"],["b","a"])]:
        yield "navigation_shards",dict(prefix="p",excluded=pack(excluded),names=pack(names)),pack(["p -- "]+[x for x in names if x not in excluded])
    for prefix,excluded,names in [("",b"",b"a\0"),("p",b"",b"a"),("p",b"x",b"a\0"),("p",b"",b""),
                                  ("p",b"x\0",b"x\0"),("p",b"\0",b"x\0"),("p",b"",b"\0"),("p",b"",b"a\0\0"),
                                  ("p",b"\xff\0",b"a\0"),("p",b"",b"\xff\0"),(b"\xff",b"",b"a\0")]:
        yield "navigation_shards",dict(prefix=prefix,excluded=excluded,names=names),None
    args=dict(cold="/",seed="",capture=0,count=1,mode=2,delay=1)
    for bad in ["",b"\xff","a\0b"]:
        yield "navigation_appearance",dict(id=bad,dark=False),None
        yield "navigation_phase",dict(args,cold=bad),None
        if bad:yield "navigation_phase",dict(args,seed=bad),None
    for changes in [dict(mode=4),dict(delay=2),dict(delay=4294967295)]:
        yield "navigation_phase",dict(args,**changes),None
    yield "navigation_phase",args,pack(["--tree","phase-0.json","--navigation-walk","walk.json","--url","/","--applier-seed","","--delay-paint-at","1"])
    for index in [2,4294967295]:
        yield "navigation_frame",dict(capture=0,index=index,count=1),None
    stamp=18446744073709551615
    yield "navigation_frame",dict(capture=stamp,index=4294967295,count=4294967295),pack([f"phase-{stamp}.json",f"phase-{stamp}-4294967295.png"])


def main():
    pin=compiler_guard.identity()
    if "build" not in sys.argv:
        phase.harvest()
        for file in ("phase.jsonl","phase-sources.json"):
            assert (here/file).read_bytes()==(work/file).read_bytes(),file
    replay.providers=providers
    rows=list(vectors())
    extra=list(controls())
    replay.consume(rows)
    unique=list({(op,tuple(args.items()),want):(op,args,want) for op,args,want in rows}.values())
    replay.replay(unique+extra)
    compiler_guard.verify(pin)
    result=dict(**pin,cases=len(unique),requests=len(rows),controls=len(extra),source=sha256(replay.source().encode()).hexdigest(),
                vectors=sha256((here/"phase.jsonl").read_bytes()).hexdigest())
    (work/"nav-phase-results.json").write_text(json.dumps(result,indent=2)+"\n")
    print(result)


if __name__=="__main__":main()
