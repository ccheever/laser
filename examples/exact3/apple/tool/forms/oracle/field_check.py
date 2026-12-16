"""Walk input comparisons. The original helpers retain ownership of UI assertions."""
from replay import *
import fields


def vectors():
    for line in (here/"fields.jsonl").read_text().splitlines():
        op,*words=json.loads(line)
        if op=="build":
            kind,dev,name,file,bundle=words
            yield "forms_field_build",dict(image=kind=="image",development=dev,name=name,file=file),pack([kind,"development" if dev else "release",name,file])
        elif op=="install":
            assert words==[bundle]
            yield "simulator_install",dict(id="FORM-UDID",path=bundle),pack(["simctl","install","FORM-UDID",bundle])
        elif op=="plist":
            yield "forms_plist",dict(bundle=bundle),pack(words[0])
        elif op=="xctest":
            yield "forms_keyboard",dict(return_only=words[0]=="testKeyboardReturn"),pack(words)
        elif op=="walk":
            path,stamp,raw,argv,checkpoints=words
            assert path==bundle
            steps=json.loads(raw)
            pairs=b"".join(pack([x for row in step.items() for x in row])+b"\0" for step in steps)
            yield "forms_steps",dict(pairs=pairs,count=len(steps)),pack([raw])
            yield "forms_walk",dict(cold=argv[5],seed=argv[-1],capture=stamp,count=len(steps)),pack(argv+checkpoints)
        else:assert op in ["plan","case"]


def controls():
    for pairs,n in [(b"",1),(b"a",0),(b"a\0",1),(b"a\0x\0",1),(b"\0",1),(b"\xff\0x\0\0",1),
                    (b"a\0x\0\0",0),(b"a\0x\0\0x",1),(b"a\0x\0\0\0",1)]:
        yield "forms_steps",dict(pairs=pairs,count=n),None
    for value in ["",'café\n\t"\\中']:
        yield "forms_steps",dict(pairs=pack(["a",value,""]),count=1),pack([json.dumps([{"a":value}],ensure_ascii=False,separators=(",",":"))])
    for op,args,required in [
        ("forms_field_build",dict(image=False,development=True,name="a",file="b"),["name","file"]),
        ("forms_plist",dict(bundle="a"),["bundle"]),
        ("forms_walk",dict(cold="/",seed="",capture=1,count=1),["cold","seed"])
    ]:
        for key in required:
            for bad in (b"",b"bad\0field",b"\xff"):
                if key=="seed" and not bad:continue
                yield op,dict(args,**{key:bad}),None
    for n in [65,4294967295]:
        yield "forms_walk",dict(cold="/",seed="",capture=1,count=n),None


def main():
    pin=compiler_guard.identity()
    if "build" not in sys.argv:
        fields.harvest()
        for file in ["fields.jsonl","field-sources.json"]:
            assert (here/file).read_bytes()==(work/file).read_bytes()
    requests=list(vectors())
    extra=list(controls())
    consume(requests)
    unique=list({(op,tuple(args.items()),want):(op,args,want) for op,args,want in requests}.values())
    replay(unique+extra)
    compiler_guard.verify(pin)
    result=dict(**pin,exact3_pin=env["EXACT3_PIN"],inputs=sha256((here/"fields.jsonl").read_bytes()).hexdigest(),
                k=sha256(source().encode()).hexdigest(),requests=len(requests),distinct=len(unique),controls=len(extra),simulator="unobserved")
    (work/"field-results.json").write_text(json.dumps(result,indent=2)+"\n")
    print(result)


if __name__=="__main__":
    main()
