"""Replay public Rust harnesses over an intercepted adapter and check captured calls."""
import gzip
import shutil
from pathlib import Path
import re
from fixtures import fixture


def public_cases(d,work,libm,call):
    linked=work/"libtraced.rlib"
    call("rustc","--edition=2021","-O","--crate-type","rlib","--crate-name","traced",
         "--extern","laser_motion="+str(work/"liblaser_motion.rlib"),d/"integrated/motion/src/lib.rs","-o",linked)
    inventory={}
    counts={}
    for entry in "velocity word easing math spring uikit property color path transition parse animation animation_parse engine_links".split():
        fixture(d,entry)
        binary=work/("trace_"+entry)
        test=entry=="velocity"
        call("rustc","--edition=2021",*(["--test"] if test else []),
             "--extern","stock="+str(linked),"-Ldependency="+str(work),"--extern","libm="+str(libm),
             d/(entry+".rs"),"-o",binary)
        args=["--nocapture","--test-threads=1"] if test else []
        raw=call(binary,*args,env={"MOTION_OMIT":""})
        marker=r"@MOTION_K@(motion_\w+)@\n"
        names=set(re.findall(marker,raw))
        assert names,entry
        data=re.sub(marker,"",raw)
        if test:
            data="\n".join(re.findall(r"VECTOR (.*)",data))+"\n"
        packed=Path("oracle")/(entry+".bin.gz")
        if packed.exists():
            expected=gzip.decompress(packed.read_bytes())
            result=bytes.fromhex(data)
        else:
            expected=(Path("oracle")/(entry+".txt")).read_bytes()
            result=data.encode()
        if expected!=result:
            pos=next((i for i,(a,b) in enumerate(zip(expected,result)) if a!=b),min(len(expected),len(result)))
            raise AssertionError((entry,pos,len(expected),len(result),expected[pos:pos+24].hex(),result[pos:pos+24].hex()))
        counts[entry]=len(data.splitlines())
        print("adapter",entry,counts[entry],len(names),flush=True)
        for name in names:
            inventory.setdefault(name,(binary,args))
    return inventory,counts


def edges(d,work,lib,call):
    results=[]
    for kind in ("stock","integrated"):
        folder=work/("edges_"+kind)
        if folder.exists():shutil.rmtree(folder)
        shutil.copytree(d/kind/"motion/src",folder)
        with (folder/"lib.rs").open("a") as out:
            out.write("\n"+(Path("oracle/adapter_edges.rs")).read_text())
        with (folder/"engine.rs").open("a") as out:
            out.write("\npub(crate) fn probe_engine()->Result<(), EngineError>{validate_value(Property::Opacity,Value::ZERO)}\n")
        flags=[]
        if kind=="stock":
            for dep,path in lib.items():
                if dep!="exact_motion":
                    flags+=["--extern",dep+"="+str(path),"-Ldependency="+str(path.parent)]
        else:
            flags+=["--extern","laser_motion="+str(work/"liblaser_motion.rlib"),"-Ldependency="+str(work)]
        binary=folder/"run"
        call("rustc","--edition=2021",*flags,folder/"lib.rs","-o",binary)
        result=call(binary,env={"MOTION_OMIT":""})
        (folder/"out").write_text(result)
        marker=r"@MOTION_K@(motion_\w+)@\n"
        names=set(re.findall(marker,result))
        results.append(re.sub(marker,"",result))
    assert results[0]==results[1], "compare edges_stock/out with edges_integrated/out"
    return names,binary,len(results[0].splitlines())
