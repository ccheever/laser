"""Compare native bar fixtures, preserving input and execution order."""
from replay import *
import bars


def vectors():
    rows=iter(line.split("\t") for line in (here/"bars.tsv").read_text().splitlines())
    product=0
    compiled=[]
    launched=[]
    for op,*args in rows:
        if op=="input":
            index,out,count,*words=args
            assert int(index)==len(compiled)
            compiled.append(out)
            key,*expected=next(rows)
            assert key=="compile"
            n=int(count)
            yield "forms_bar_swift",dict(sdk="@SDK",arm=True,output=out,defines=pack(words[:n]),files=pack(words[n:])),pack(expected)
        elif op=="spawn":
            binary=args[-1]
            assert binary in compiled
            launched.append(binary)
            yield "forms_bar_spawn",dict(id="FORM-UDID",bin=binary),pack(args)
        else:
            assert op=="product"
            yield "forms_bar_product",dict(root="@ROOT",index=product),pack(args)
            product+=1
    assert sorted(compiled)==sorted(launched) and len(compiled)==17 and product==2


def controls():
    for op,fields in [
        ("forms_bar_swift",dict(sdk="s",arm=True,output="out",defines=b"D\0",files=b"f\0")),
        ("forms_bar_product",dict(root="root",index=1)),
        ("forms_bar_spawn",dict(id="i",bin="x")),
    ]:
        for field,value in fields.items():
            if isinstance(value,int):continue
            for bad in (b"",b"\0",b"x\0y",b"\xff",b"\xff\0"):
                if field=="defines" and bad==b"":continue
                yield op,dict(fields,**{field:bad}),None
    for i in (2,4294967295):
        yield "forms_bar_product",dict(root="root",index=i),None
    op,fields,expected=next(vectors())
    yield op,dict(fields,arm=False),expected.replace(b"arm64-",b"x86_64-")


def swift(commands):
    home=work/"swift-home"
    home.mkdir(exist_ok=True)
    host=dict(os.environ,HOME=str(home),CFFIXED_USER_HOME=str(home),CLANG_MODULE_CACHE_PATH=str(home/"clang"))
    sdk=subprocess.check_output(["xcrun","--sdk","iphonesimulator","--show-sdk-path"],text=True,env=host).strip()
    assert Path(sdk).is_dir()
    inputs=json.loads((here/"bar-files.json").read_text())
    results=[]
    for name,words in commands:
        if name!="forms_bar_swift":continue
        i=len(results)
        folder=bars.work/f"case-{i}"
        argv=[s.replace("@SDK",sdk).replace("@ROOT",str(bars.root)) for s in words]
        assert argv[:3]==["--sdk","iphonesimulator","swiftc"] and argv[-2]=="-o"
        output=(folder/argv[-1]).resolve()
        assert output.is_relative_to(folder)
        files={s:sha256((folder/real).read_bytes()).hexdigest() for s,real in zip(words,argv) if s.endswith(".swift")}
        assert files==inputs[i]
        with (work/f"swift-{i}.log").open("w") as log:
            status=subprocess.call(["xcrun",*argv,"-j1","-module-cache-path",str(home/"swift")],
                                   cwd=folder,env=host,stdout=log,stderr=subprocess.STDOUT)
        print("Swift",i,words[-1],status,flush=True)
        results.append(dict(case=i,output=words[-1],exit=status,bytes=output.stat().st_size if not status else None))
        (work/"swift.json").write_text(json.dumps(results,indent=2)+"\n")
    assert len(results)==17 and all(not row["exit"] and row["bytes"] for row in results)
    return results


def main():
    pin=compiler_guard.identity()
    if "build" not in sys.argv:
        bars.harvest()
        for f in ("bars.tsv","bar-files.json"):
            assert (here/f).read_bytes()==(bars.work/f).read_bytes()
    rows=list(vectors())
    extra=list(controls())
    commands=consume(rows)
    replay(rows+extra)
    receipt=dict(**pin,exact3_pin=os.environ["EXACT3_PIN"],inputs=sha256((here/"bars.tsv").read_bytes()).hexdigest(),
                 k=sha256(source().encode()).hexdigest(),original_requests=len(rows),controls=len(extra),simulator="unobserved")
    if "swift" in sys.argv:
        receipt["swift"]=swift(commands)
    compiler_guard.verify(pin)
    (work/"bar-results.json").write_text(json.dumps(receipt,indent=2)+"\n")


if __name__=="__main__":
    main()
