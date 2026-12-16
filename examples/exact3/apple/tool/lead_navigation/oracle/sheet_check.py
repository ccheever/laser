"""Compare both kinds of modal compiler commands and each requested launch."""
from hashlib import sha256
from stock import *
import sheet
import replay
import compiler_guard

pack=replay.pack
replay.group=group


def vectors():
    rows=iter(x.split("\t") for x in (here/"sheet.tsv").read_text().splitlines())
    slot=0
    launches=[]
    for op,*words in rows:
        if op=="request":
            if words[-1]=="":words.pop()
            launches.append(words)
            continue
        assert op=="sdk"
        key,index,*swift=next(rows)
        assert key=="swift" and int(index)==slot
        key,*sign=next(rows)
        assert key=="sign"
        folder="bounds" if slot<13 else "./target/"+("modal-present" if slot<16 else "modal-chain")+"/41"
        yield "navigation_sheet",dict(slot=slot,arm=True,dir=folder,root=".",sdk="@SDK"),pack(words+swift+sign)
        slot+=1
    assert slot==22 and len(launches)==28
    for collapse in (True,False):
        requests=launches if collapse else launches[:1]+launches[5:]
        for i,words in enumerate(requests):
            yield "navigation_sheet_run",dict(index=i,collapse=collapse),pack(words)


def controls():
    calls=list(vectors())
    for i in (0,12,13,21):
        op,args,want=calls[i]
        if i<13:want=want.replace(b"arm64-",b"x86_64-")
        yield op,dict(args,arm=False),want
    for key in ("root","dir","sdk"):
        for bad in ("",b"\0",b"\xff"):
            yield op,dict(args,**{key:bad}),None
    for slot in (22,4294967295):
        yield op,dict(args,slot=slot),None
    for collapse in (True,False):
        for index in (28 if collapse else 24,4294967295):
            yield "navigation_sheet_run",dict(index=index,collapse=collapse),None


def main():
    pin=compiler_guard.identity()
    if "build" not in sys.argv:
        sheet.harvest()
        for name in ("sheet.tsv","sheet-files.json"):
            assert (here/name).read_bytes()==(work/name).read_bytes()
    rows=list(vectors())
    extra=list(controls())
    replay.consume(rows)
    replay.replay(rows+extra)
    compiler_guard.verify(pin)
    result=dict(**pin,cases=len(rows),controls=len(extra),source=sha256(replay.source().encode()).hexdigest(),
                vectors=sha256((here/"sheet.tsv").read_bytes()).hexdigest(),
                inputs=sha256((here/"sheet-files.json").read_bytes()).hexdigest(),swift_compiled=False)
    (work/"nav-sheet-results.json").write_text(json.dumps(result,indent=2)+"\n")
    print(result)


if __name__=="__main__":main()
