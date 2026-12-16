"""Validate product, launch, and tab inputs from the original controller loops."""
from stock import *
import controllers
from hashlib import sha256
import replay
import compiler_guard
import phase_check

replay.group=group
pack=replay.pack


def vectors():
    jobs={}
    resets=0
    launches=0
    for line in (here/"controllers.jsonl").read_text().splitlines():
        op,*words=json.loads(line)
        if op=="build":
            dev,name,path,bundle=words
            jobs[bundle]=len(jobs)
            yield "forms_field_build",dict(image=False,development=dev,name=name,file=path),pack(["app","development" if dev else "release",name,path])
        elif op=="install":
            bundle,=words
            assert bundle in jobs
            yield "simulator_install",dict(id="NAV-UDID",path=bundle),pack(["simctl","install","NAV-UDID",bundle])
        elif op=="launch":
            bundle,argv=words
            mode=[0,0,1,1,3,3,2,4,4,5,5,5,5,6,6][jobs[bundle]]
            slot=0
            if mode==0:slot=launches%8
            elif mode==1:
                slot=resets
                resets+=1
            elif mode==2:slot=launches-29
            scene=argv[-1] if mode==0 else ""
            yield "navigation_controller",dict(mode=mode,slot=slot,scene=scene),pack(argv)
            launches+=1
        elif op=="tabs":
            tabs,resources=words
            yield "navigation_tabs",dict(tabs=bytes(tabs),resources=resources),pack(["3","1"])
        elif op=="shards":
            prefix,excluded,names,expected=words
            assert len(expected)==14 and prefix.endswith(" -- ")
            yield "navigation_shards",dict(prefix=prefix[:-4],excluded=pack(excluded),names=pack(names)),pack([prefix,*expected])
        else:assert op in ("plan","held")
    assert launches==44 and resets==11 and len(jobs)==15


def controls():
    for mode,limit in enumerate([8,11,7,1,1,1,1,0]):
        yield "navigation_controller",dict(mode=mode,slot=limit,scene="s" if not mode else ""),None
    for mode,scene in [(0,""),(0,b"\0"),(0,b"\xff"),(1,"s")]:
        yield "navigation_controller",dict(mode=mode,slot=0,scene=scene),None
    for tabs in (b"\2",b"\xff",b"\1\2"):
        yield "navigation_tabs",dict(tabs=tabs,resources=1),None
    for tabs in (b"",b"\0",b"\1",b"\0\1\1"):
        yield "navigation_tabs",dict(tabs=tabs,resources=4294967295),pack([str(sum(tabs)),"4294967295"])


def main():
    pin=compiler_guard.identity()
    if "build" not in sys.argv:
        controllers.harvest()
        for name in ["controllers.jsonl","controller-sources.json"]:
            assert (here/name).read_bytes()==(work/name).read_bytes()
    replay.providers=phase_check.providers
    rows=list(vectors())
    extra=list(controls())
    replay.consume(rows)
    replay.replay(rows+extra)
    compiler_guard.verify(pin)
    result=dict(**pin,cases=len(rows),controls=len(extra),source=sha256(replay.source().encode()).hexdigest(),
                vectors=sha256((here/"controllers.jsonl").read_bytes()).hexdigest())
    (work/"nav-controller-results.json").write_text(json.dumps(result,indent=2)+"\n")


if __name__=="__main__":main()
