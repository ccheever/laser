"""Replay generated PNG comparisons and logical-clock trials separately from live device cases."""
from stock import *
from hashlib import sha256
import paint
import replay
import compiler_guard

replay.group=group
pack=replay.pack
data=here/"paint.jsonl"


def vectors():
    for line in data.read_text().splitlines():
        op,*words=json.loads(line)
        if op=="sample":
            width,height,channels,pixels,x,y,w,h,scale,shown,rgb,ink,ready=words
            args=dict(width=width,height=height,channels=channels,pixels=bytes(pixels),x=x,y=y,w=w,h=h,scale=scale,shown=shown)
            yield "navigation_sample",args,pack([*map(str,rgb),str(ink),"yes" if ready else "no"])
        elif op=="near":
            actual,wanted,result=words
            yield "navigation_near",dict(actual=bytes(actual),wanted=bytes(wanted)),pack(["yes" if result else "no"])
        else:
            assert op=="capture"
            delay,frames,checkpoint,log=words
            trace=b"".join(bytes(frame[:4])+frame[-1].to_bytes(4,"little") for frame in frames)
            yield "navigation_capture",dict(delay=delay,index=2,checkpoint=checkpoint,frames=trace),pack(log)


def controls():
    _,args,_=next(vectors())
    for patch in (dict(width=0),dict(height=0),dict(channels=2),dict(channels=5),dict(scale=0),dict(scale=5),
                  dict(width=0,pixels=b""),dict(height=0,pixels=b""),dict(channels=2,pixels=bytes(2)),
                  dict(channels=5,pixels=bytes(5)),dict(height=2),dict(pixels=bytes(4)),dict(width=4294967295,height=4294967295)):
        yield "navigation_sample",dict(args,**patch),None
    for a,b in [(2,3),(3,2),(4,3),(3,4)]:
        yield "navigation_near",dict(actual=bytes(a),wanted=bytes(b)),None
    for path,frames,expect in [
        ("",b"",None),("x\0",b"",None),("x",bytes(7),None),("x",b"\xff\0\xff\1"+bytes(4),None),
        ("x",b"\0\0\0\2"+bytes(4),None),("x",b"",["capture"]),("x",bytes(8),["75","capture"]),
        ("x",bytes(4)+b"\xff"*4,["seed never covered paint at checkpoint 77"])]:
        yield "navigation_capture",dict(delay=True,index=77,checkpoint=path,frames=frames),None if expect is None else pack(expect)


def main():
    pin=compiler_guard.identity()
    if "build" not in sys.argv:
        paint.harvest()
        assert (work/data.name).read_bytes()==data.read_bytes()
    rows=list(vectors())
    extra=list(controls())
    replay.consume(rows)
    replay.replay(rows+extra)
    compiler_guard.verify(pin)
    result=dict(**pin,cases=len(rows),controls=len(extra),source=sha256(replay.source().encode()).hexdigest(),
                vectors=sha256(data.read_bytes()).hexdigest(),simulator=False)
    (work/"nav-paint-results.json").write_text(json.dumps(result,indent=2)+"\n")
    print(result)


if __name__=="__main__":main()
