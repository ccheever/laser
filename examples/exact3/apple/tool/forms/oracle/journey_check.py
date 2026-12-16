"""The records include refused edits, not just paths that reach the UI boundary."""
from replay import *
import journey


def vectors():
    number=-1
    ids=[]
    for line in (here/"journeys.jsonl").read_text().splitlines():
        op,words=json.loads(line)
        if op=="case":
            number+=1
            folder,=words
            ids=[]
            phases=0
        elif op=="replace":
            text,anchor,replacement,status,value=words
            yield "forms_replace",dict(text=text,anchor=anchor,replacement=replacement),pack([status,value])
        elif op=="product":
            kind,name,file,identifier,bundle=words
            yield "forms_product",dict(scenario=number,slot=len(ids),dir=folder),pack([kind,name,file])
            ids.append(identifier)
        elif op=="simctl":
            action,device,value=words[:3]
            assert action in ("install","get_app_container")
            yield "forms_device",dict(id=device,value=value,install=action=="install"),pack(["simctl",*words])
        elif op=="xcrun":
            yield "forms_frames",dict(scenario=number,root="@ROOT",dir=folder),pack(words)
        elif op=="bun":
            profiles=json.loads(words[2])
            for slot,identifier in enumerate(ids):
                names=[r["name"] for r in profiles if r["identifier"]==identifier]
                assert names
                yield "forms_profile",dict(scenario=number,slot=slot),pack(names)
            yield "forms_journey",dict(scenario=number,root="@ROOT",id="FORM-UDID",dir=folder,identifiers=pack(ids)),pack(words)
        elif op=="xcodebuild":
            yield "forms_observe",dict(id="FORM-UDID",dir=folder,build=phases==0),pack(words)
            phases+=1
        elif op=="end":
            name,error=words
            assert bool(error)==(number==2)
            if error:
                assert not ids and phases==0 and 'matched 0 times' in error
            else:
                assert ids and phases==2
            if number==6:
                number=7
                folder="@ROOT"
                ids=[]
        elif op=="helper":
            assert "matched 0 times" in words[1]
        else:assert op in ("prebuild","preflight","lease")
    assert number==7 and len(ids)==5


def controls():
    yield "forms_profile",dict(scenario=7,slot=0),None
    yield "forms_journey",dict(scenario=2,root=".",id="i",dir="d",identifiers=b""),None
    for cap in (0,1,80,96,101):
        yield "forms_journey",dict(scenario=4,root=".",id="i",dir="d",identifiers=b"a\0b\0"),(cap,None)
    yield "forms_replace",dict(text="\u0080",anchor="",replacement="!"),pack(["error",'seed anchor "" matched 2 times'])
    yield "forms_replace",dict(text=b"\xc0\x80",anchor="",replacement="!"),None
    for scenario,n in enumerate([4,10,0,5,2,2,2,5,0]):
        yield "forms_product",dict(scenario=scenario,slot=n,dir="d"),None
        yield "forms_profile",dict(scenario=scenario,slot=n),None
    for op,args in (
        ("forms_product",dict(scenario=0,slot=0,dir="d")),
        ("forms_device",dict(id="i",value="b",install=True)),
        ("forms_frames",dict(scenario=1,root=".",dir="d")),
        ("forms_observe",dict(id="i",dir="d",build=True)),
        ("forms_journey",dict(scenario=4,root=".",id="i",dir="d",identifiers=b"a\0b\0")),
        ("forms_replace",dict(text="a",anchor="a",replacement="b")),
    ):
        for key in args:
            if isinstance(args[key],int):continue
            for bad in (b"",b"\x00",b"\xff"):
                if op=="forms_replace" and not bad:continue
                yield op,dict(args,**{key:bad}),None
    for value in (b"a",b"a\0",b"a\0b",b"a\0b\0c\0",b"\xff\0b\0",b"a\0\0"):
        yield "forms_journey",dict(scenario=4,root=".",id="i",dir="d",identifiers=value),None
    for i in (0,5):
        yield "forms_frames",dict(scenario=i,root=".",dir="d"),b""
    for i in (2,7,4294967295):
        yield "forms_journey",dict(scenario=i,root=".",id="i",dir="d",identifiers=b"a\0b\0"),None
        yield "forms_frames",dict(scenario=i,root=".",dir="d"),None
    yield "forms_replace",dict(text="aaa",anchor="aa",replacement="!"),pack(["ok","!a"])
    yield "forms_replace",dict(text="",anchor="",replacement="!"),pack(["ok","!"])
    yield "forms_replace",dict(text="α",anchor="",replacement="!"),pack(["error",'seed anchor "" matched 2 times'])


def main():
    pin=compiler_guard.identity()
    if "build" not in sys.argv:
        journey.harvest()
        assert (here/"journeys.jsonl").read_bytes()==(work/"journeys.jsonl").read_bytes()
        assert (here/"contracts.json").read_bytes()==(work/"contracts.json").read_bytes()
    rows=list(vectors())
    extra=list(controls())
    consume(rows)
    replay(rows+extra)
    compiler_guard.verify(pin)
    receipt=dict(**pin,exact3_pin=os.environ["EXACT3_PIN"],inputs=sha256((here/"journeys.jsonl").read_bytes()).hexdigest(),
                 k=sha256(source().encode()).hexdigest(),requests=len(rows),controls=len(extra),simulator="unobserved")
    (work/"journey-results.json").write_text(json.dumps(receipt,indent=2)+"\n")


if __name__=="__main__":
    main()
