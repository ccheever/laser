"""Count actual packets, independently of the generated K wrapper count."""
from collections import Counter

def counts(name,data):
    if name=="visits":
        assert len(data)==80
        return {"cases":4}
    if name in ("keys","frames","trace"):
        width={"keys":20,"frames":72,"trace":60}[name]
        assert len(data)%width==0
        return {"cases":len(data)//width}
    cursor=0
    def advance(n):
        nonlocal cursor
        cursor+=n
        assert cursor<=len(data)
    def word():
        advance(4)
        return int.from_bytes(data[cursor-4:cursor],"little")
    def span():
        advance(word())
    result=Counter()
    while cursor<len(data):
        result["cases"]+=1
        if name=="publication":
            mode=word()
            result[("apply","drawing","membership","membership")[mode]]+=1
            advance(124)
            for _ in range(5): advance(4+8*word())
            advance(8)
            advance(4+8*word())
            advance(8)
            names=word()
            advance(4)
            size=word()
            advance(4+names+size)
            continue
        if name=="navigation":
            advance(8)
            for _ in range(3): advance(4+8*word())
            advance(16)
            advance(4+8*word())
            continue
        if name=="placements":
            def wide():
                n=word()
                advance(4)
                return n
            op=wide()
            if op==0:
                result["updates"]+=1
                advance(16)
                advance(24*wide())
                for _ in range(4): advance(8*wide())
            elif op==1:
                result["frames"]+=1
                advance(80)
            elif op==2:
                result["removals"]+=1
                advance(16)
            else:
                assert op==3
                result["resets"]+=1
            continue
        if name=="tabs":
            span()
            advance(4)
            advance(word()*40+4)
            result["targets"]+=3
            continue
        if name=="positions":
            n=word()
            advance(4+n*8+8+(n+3)*80)
            result["selections"]+=(n+3)*4
            continue
        if name.endswith("_source"):
            advance(4)
            advance(4*word())
            span()
            continue
        if name=="features":
            advance(4)
            for _ in range(3): advance(4*word())
            continue
        if name=="refresh":
            span()
            advance(4)
            advance(8*word())
            result["refusals"]+=word()
            advance(8)
            continue
        if name=="ui":
            span()
            span()
            span()
        elif name=="emit":
            size=word()
            result["refusals"]+=size>>31
            advance(size&0x7fffffff)
            span()
        elif name=="rich":
            advance(2*word()+12)
        elif name=="measure":
            start=cursor
            advance(8)
            for _ in range(word()):
                span()
                advance(4)
            advance(cursor-start+24)
        elif name=="catalogue":
            span()
            advance(4*word())
            advance(4*word())
        elif name=="traits":
            advance(4)
            span()
            advance(4)
        elif name=="tiers":
            tag=word()
            if tag==2:
                result["swift"]+=1
                span()
                advance(4)
            elif tag==0:
                advance(36)
            else:
                result["scopes"]+=1
                advance(8*word())
                advance(4*word())
        elif name in ("pairs","image_pairs"):
            advance(word()*4)
            if word()!=0: result["seeds"]+=1
            if word()!=0xffffffff: result["measured"]+=1
            calls=word()
            if calls!=0xffffffff:
                result["indexed"]+=1
                result["requests"]+=calls
                advance(8*calls)
            n=word()
            result["replacements"]+=n
            advance(8*n)
        elif name=="apply":
            op=word()
            if op==0:
                result["resets"]+=1
                continue
            if op==2:
                result["targets"]+=1
                advance(16)
            else:
                assert op==1
                result["applies"]+=1
                span()
            result["refusals"]+=int(word()!=0)
            span()
            if op==1:
                advance(8)
                for _ in range(word()):
                    advance(28)
                    span()
        elif name=="payload":
            span()
            if word():
                advance(4)
                for _ in range(4): span()
        elif name=="roles":
            span()
            advance(8)
            span()
            span()
        elif name=="styles":
            advance(8+12*(word()%6))
            if word(): advance(72)
        elif name=="layouts":
            span()
            for _ in range(word()):
                result["fields"]+=1
                span()
                advance(16)
            advance(8)
            for _ in range(word()):
                result["padding"]+=1
                span()
                advance(8)
        elif name in ("exgl","wire"):
            if name=="wire":
                result["shadow" if data[cursor]<4 else "motion"]+=1
            advance(1)
            span()
            if name=="wire": result["refusals"]+=word()
            span()
        else: raise ValueError(name)
    return dict(result)
