"""Request and failure order, compiled route variants and measured-height controls."""
from stock import *
from hashlib import sha256
import fixtures
import replay
import compiler_guard

replay.group=group
pack=replay.pack
data=here/"fixtures.jsonl"


def vectors():
    rows=[json.loads(x) for x in data.read_text().splitlines()]
    for n,indices in [(1,[0,1,2,7]),(2,[3,4,5,8]),(1,[6]),(3,list(range(9,16)))]:
        replies=b""
        args=dict(pid=41,nanos=1700000000000000000+n,build=n==3,development=True)
        contract=rows[indices[2]][2] if len(indices)>2 else rows[5][2]
        for index in indices:
            op,*words=rows[index]
            ok=op!="build"
            if op=="create":ok=words.pop()
            if op=="build":words[1]="development" if words[1] else "release"
            yield "navigation_fixture",dict(args,replies=replies,contract=contract),pack([op,*words])
            replies+=bytes([ok])
    for slot,(op,expected) in enumerate(rows[16:22]):
        assert op=="compile"
        yield "navigation_route",dict(source=rows[16][1],slot=slot),pack([expected])


def controls():
    rows=[json.loads(x) for x in data.read_text().splitlines()]
    for i,(op,value,source,path,text) in enumerate(rows[22:]):
        assert op=="header"
        yield "navigation_header",dict(source=source,reference=int(value*64),slot=i%3),pack([path,text])
    for source,ref,slot in [("header ",0,1),("",64,2),("header ",64,3),(b"header \xff",64,1)]:
        yield "navigation_header",dict(source=source,reference=ref,slot=slot),None
    for units in [1,2,3,21,33,64,65,3001]:
        value=("%f"%((units-1)/64)).rstrip("0").rstrip(".")
        yield "navigation_header",dict(source="header header ",reference=units,slot=2),pack(["target/navigation-header-height-"+value,"header height="+value+" header "])
    route='navigationScroll="body" id="body"'
    for source,slot in [("",0),(route,6),(route+route,1),(route+' id="body"',1),('navigationScroll="body"',2),(route+"\0",3)]:
        yield "navigation_route",dict(source=source,slot=slot),None
    name="navigation-late-scroll-18-100"
    path="target/"+name
    product="target/skelios/simulator-"+name+"-release"
    for replies,expected in [
        ("0",[]),("00",None),("2",None),("10",["remove",path]),("110",["remove",path]),
        ("111",["create",product]),("1110",["remove",path]),("1111",["build",name,"release",path+"/app.contract"]),
        ("11111",["remove",product]),("11110",["remove",product]),("111100",["remove",path]),
        ("1111111",[]),("11111111",None)]:
        yield "navigation_fixture",dict(pid=18,nanos=100,build=True,development=False,replies=bytes(map(int,replies)),contract="x"),None if expected is None else pack(expected)
    yield "navigation_fixture",dict(pid=18,nanos=100,build=False,development=True,replies=b"",contract=b"\xff"),None


def main():
    pin=compiler_guard.identity()
    if "build" not in sys.argv:
        fixtures.harvest()
        assert (work/data.name).read_bytes()==data.read_bytes()
    rows=list(vectors())
    extra=list(controls())
    replay.consume(rows)
    replay.replay(rows+extra)
    compiler_guard.verify(pin)
    result=dict(**pin,cases=len(rows),controls=len(extra),source=sha256(replay.source().encode()).hexdigest(),
                vectors=sha256(data.read_bytes()).hexdigest())
    (work/"nav-fixtures-results.json").write_text(json.dumps(result,indent=2)+"\n")
    print(result)


if __name__=="__main__":main()
