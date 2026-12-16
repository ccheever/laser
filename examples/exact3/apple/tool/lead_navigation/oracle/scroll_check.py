"""Compile the actual launch, staging and response loops without opening a socket."""
from hashlib import sha256
from collections import Counter
from stock import *
import shutil
from fields import lines,src,tests
import replay
import compiler_guard

replay.group=group
pack=replay.pack


def harvest():
    s=lines(src/"late_scroll.rs")
    inset=lines(src/"inset_work.rs")
    main=(here/"scroll.rs").read_text()
    for key,value in {
        "STAGE":s(74,78),
        "START":lines(tests/"navigation.rs")(300,300),
        "INSETS":inset(24,24)+"let product=development;\n"+inset(35,54)+"}}}",
        "EMPTY":s(92,92)+"let product=development;\n"+s(99,108)+"}",
        "RETAINED":s(165,165)+"let product=development;\n"+s(168,173)+s(176,185)+"}}",
        "LATE":s(251,263)+s(267,267)+s(269,269)+"let product=&product;\n"+s(337,342)+
               s(347,358)+'emit(&["checkpoint",&format!("late-scroll-{stage}"),path]);\n'+
               s(367,369)+'emit(&["hold"]);\n'+s(370,376)+"}}",
    }.items():
        assert main.count("// "+key)==1
        main=main.replace("// "+key,value)
    for name in ["late_scroll.contract","empty_first_scroll.contract"]:
        shutil.copyfile(src/name,work/name)
    (work/"scroll.rs").write_text(main)
    subprocess.run(["rustc","--edition=2021","scroll.rs","-o","scroll"],cwd=work,check=True)
    data=subprocess.check_output([work/"scroll"],cwd=work)
    pos=0
    rows=[]
    current=[]
    while pos<len(data):
        n=int.from_bytes(data[pos:pos+4],"little")
        pos+=4
        if n==4294967295:
            rows.append(current)
            current=[]
        else:
            current.append(data[pos:pos+n].decode())
            pos+=n
    assert pos==len(data) and not current
    result="".join(json.dumps(x,separators=(",",":"))+"\n" for x in rows)
    (work/"scroll.jsonl").write_text(result)
    print(Counter(row[0] for row in rows))


def vectors():
    schedule=Counter()
    rows=iter(json.loads(x) for x in (here/"scroll.jsonl").read_text().splitlines())
    for op,*words in rows:
        if op=="source":
            tag,name,text=next(rows)
            assert tag=="staged"
            yield "navigation_stage",dict(template=words[0],origin=words[1]),pack([text])
        elif op=="start":
            dev=words[0]=="dev"
            slot=schedule[case,dev]
            schedule[case,dev]+=1
            args=dict(development=dev,slot=slot)
            if case=="insets":
                yield "navigation_insets",args,pack(words[1:])
            else:
                mode=["late","retained","empty"].index(case)
                yield "navigation_scroll",dict(mode=mode,**args),pack(words[1:])
            if case=="late":
                for index in range(4):
                    tag,checkpoint,path=next(rows)
                    assert tag=="checkpoint"
                    action=next(rows)
                    if action==["hold"]:reply=action
                    else:
                        assert action[:2]==["reply",path]
                        reply=action[2:]
                        if index==2:
                            abort=next(rows)
                            assert abort[0]=="abort"
                            reply+=abort
                    yield "navigation_reply_step",dict(index=index),pack([checkpoint,path,*reply])
        else:
            assert op in ["late","empty","insets","retained"] and not words
            case=op
    assert [schedule[case,dev] for case in ["insets","empty","retained","late"] for dev in (True,False)]==[9,3,1,1,2,1,5,1]


def controls():
    mark=b"http://127.0.0.1:1"
    for template,origin in [(b"",mark),(mark+mark,mark),(mark,b""),(b"\xff"+mark,mark),
                            (mark,b"\xff"),(mark+b"\0",mark),(mark,mark+b"\0")]:
        yield "navigation_stage",dict(template=template,origin=origin),None
    for dev in (True,False):
        for slot in [9 if dev else 3,4294967295]:
            yield "navigation_insets",dict(development=dev,slot=slot),None
        for mode,n in enumerate([5,2,1,0]):
            yield "navigation_scroll",dict(mode=mode,development=dev,slot=n if dev else min(n,1)),None
    for index in (4,4294967295):
        yield "navigation_reply_step",dict(index=index),None


def main():
    pin=compiler_guard.identity()
    if "build" not in sys.argv:
        harvest()
        assert (work/"scroll.jsonl").read_bytes()==(here/"scroll.jsonl").read_bytes()
    rows=list(vectors())
    replay.consume(rows)
    extra=list(controls())
    replay.replay(rows+extra)
    compiler_guard.verify(pin)
    result=dict(**pin,cases=len(rows),controls=len(extra),source=sha256(replay.source().encode()).hexdigest(),
                vectors=sha256((here/"scroll.jsonl").read_bytes()).hexdigest())
    (work/"nav-scroll-results.json").write_text(json.dumps(result,indent=2)+"\n")
    print(result)


if __name__=="__main__":main()
