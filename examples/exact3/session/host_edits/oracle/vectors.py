"""Render only measured projections. The live comparison also checks full rows."""
import json
from pathlib import Path
import runpy


def vectors():
    f=runpy.run_path("oracle/flow.py")
    lit,emit,trace=f["lit"],f["emit"],f["trace"]
    s=""
    for i,row in enumerate(json.loads(Path("oracle/undo.json").read_text())):
        if row[0]=="splice":
            _,a,b,start,old,written,digest,diff=row
            end=start+len(old.encode())
            length=len(written.encode())
            image=digest+old+written
            n=len(image.encode())
            lines="".join(line+"\n" for line in diff)
            s+=emit(f"image_{i}",[
                f"let a={lit(a)}",f"let b={lit(b)}",
                f"if ses_host_design(before:a,after:b)!={(start<<32)|end}: return false",
                "var hash: FixedArray[u8,64]=fixed_new()",
                f"var was: FixedArray[u8,{max(1,end-start)}]=fixed_new()",
                f"var written: FixedArray[u8,{max(1,length)}]=fixed_new()",
                f'if ses_host_splice(before:a,after:b,captured:b"",use_capture:false,start:{start},end:{end},edit digest:hash.as_mut_slice(),edit was:was.as_mut_slice(),edit replacement:written.as_mut_slice())!={n}: return false',
                f"if not hash.as_slice().eq_at(0,{lit(digest)}): return false",
                f"if not was.as_slice().eq_at(0,{lit(old)}): return false",
                f"if not written.as_slice().eq_at(0,{lit(written)}): return false",
                f"var restored: FixedArray[u8,{max(1,len(a.encode()))}]=fixed_new()",
                f"var lines: FixedArray[u8,{max(1,len(lines.encode()))}]=fixed_new()",
                f"let n=ses_host_inverse(text:b,digest:{lit(digest)},was:{lit(old)},start:{start},length:{length},edit after:restored.as_mut_slice(),edit diff:lines.as_mut_slice())",
                f"if n!={len(lines.encode())}: return false",
                f"if not restored.as_slice().eq_at(0,a): return false",
                f"if not lines.as_slice().eq_at(0,{lit(lines)}): return false",
            ])
            continue
        _,case,latest,expect,files,entries,growth,sent,value,source,design=row
        assert growth==sent==int(value[0]=="ok")
        assert files==int(case not in (1,6,11,12)) and entries==int(files and case!=5)
        if case==11:
            s+=emit("no_head",['if ses_host_head(count:0,current:0,previous:0,has_source:false,inverse:false)!=0: return false'])
        else:
            code=1 if case==6 else 2 if value[0]=="session.expectation" else 0
            s+=emit(f"expect_{case}",[
                f"if ses_host_expect(splice:{str(case!=6).lower()},present:true,expected:{lit(expect)},actual:{lit(latest)})!={code}: return false",
                f"if ses_host_shift(prior:9,now:{9+growth},identity:true,changed:true)!={str(bool(sent)).lower()}: return false",
            ])
        if entries:
            mode=8 if case in (8,9,10) else 7
            terminal={"ok":20,"session.source-moved":25,"session.refused":21 if case==7 else 22}[value[0]]
            events=[(0,0,1)]
            if case==3:
                events.append((2,0,terminal))
            else:
                answer={2:2,7:0,8:2,9:1,10:3}.get(case,1)
                events.append((0,0,5))
                if terminal in (21,22):
                    events.append((0,answer,terminal))
                else:
                    events.extend([(0,answer,6 if answer==3 else 7),(2 if case==4 else 0,0,terminal)])
            s+=trace(f"inverse_{case}",mode,4,events)
        if value[0]=="ok" or case==7:
            continue
        message=value[1]
        kind,a,b,left,right={
            1:(3,latest,"app.contract",0,0),12:(3,latest,"app.contract",0,0),
            2:(5,"undo","TokenSet(Kept)",0,0),9:(5,"undo","StyleSet(Kept)",0,0),
            6:(2,"web","",0,0),11:(1,"web","",0,0),
        }.get(case,(4,"app.contract",latest,0,0))
        if kind==3:
            left=source.encode().index(b"16")
            right=left+2
        size=len(message.encode())
        s+=emit(f"diagnostic_{case}",[
            f"var dst: FixedArray[u8,{size}]=fixed_new()",
            f"if ses_host_refusal(kind:{kind},a:{lit(a)},b:{lit(b)},detail:b\"\",start:{left},end:{right},recovery:false,edit dst:dst.as_mut_slice())!={size}: return false",
            f"if not dst.as_slice().eq_at(0,{lit(message)}): return false",
        ])
    for i,row in enumerate(json.loads(Path("oracle/style.json").read_text())):
        if row[0]=="plain":
            _,refuse,growth,unavailable,error,source=row
            assert growth==0
            s+=trace(f"rollback_{i}",6,3,[(0,0,1),(0,0,5),(0,1,8),(0,0,9),(1,0,10),(int(refuse),0,27 if unavailable else 26)])
        else:
            _,case,growth,sent,reply,source=row
            assert sent==growth==int(reply[0]=="ok")
            if sent:
                s+=trace(f"publication_{i}",3,2,[(0,0,20)])
            else:
                s+=emit(f"no_publication_{i}",[
                    "if ses_host_select(named:false,held:true,refuses:false,identity:true)!=4: return false",
                    f"if ses_host_shift(prior:9,now:{9+growth},identity:true,changed:true): return false",
                ])
    return s
