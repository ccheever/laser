"""Feed stock fixture bytes and filesystem replies into the K writer."""
import json
from pathlib import Path


def lit(s):
    if isinstance(s,str):
        s=s.encode()
    return 'b"'+''.join(f'\\x{x:02x}' for x in s or [])+'"'


def b(value):
    return str(bool(value)).lower()


def replay():
    s=Path("oracle/replay.lsrk").read_text()
    for i,raw in enumerate(Path("oracle/vectors.jsonl").read_text().rstrip("\n").split("\n")):
        row=json.loads(raw)
        if row[0]=="calls":
            _,n,rows,queries=row
            def words(items):
                return lit(b"".join(x.to_bytes(4,"little") for x in items))
            s+=f"""
pub fn test_ses_edit_index_{i}() -> bool:
	return ses_edit_calls_case(n: {n},rows: {words(rows)},queries: {words(queries)})
"""
            continue
        if row[0]=="lines":
            _,text,sub,l,c,q,d,a,z,first,lo,hi,lines,after=row
            diff="".join(line+"\n" for line in lines)
            s+=f"""
pub fn test_ses_edit_lines_{i}() -> bool:
	return ses_edit_lines_case(text: {lit(text)},sub: {lit(sub)},l: {l},c: {c},q: {q},d: {d},a: {a},z: {z},first: {first},lo: {lo},hi: {hi},diff: {lit(diff)},after: {lit(after)})
"""
            continue
        _,case,before,after,initial,old,ready,staged,final,tag,error,source,temp,mode,claims=row
        failure,code,detail={
            "missing":(2,1,"No such file or directory (os error 2)"),
            "directory":(2,3,""),"symlink":(2,3,""),"held":(6,2,error),
            "vanished":(15,1,"No such file or directory (os error 2)"),
            "rename":(16,1,"No such file or directory (os error 2)"),
            "cannot_unlink":(7,2,"Is a directory (os error 21)"),
        }.get(case,(0,0,""))
        assert claims==int(case=="held")
        assert mode in (None,0o640)
        assert temp==(old if case=="held" else None)
        assert bytes(staged or [])==(
            after.encode() if ready else bytes(temp or []))
        s+=f"""
pub fn test_ses_edit_stage_{i}() -> bool:
	return ses_edit_trace(before: {lit(before)}, after: {lit(after)}, initial: {lit(initial)}, final: {lit(final)}, old: {b(old is not None)}, cancel: {b(case=="drop")}, failure: {failure}, code: {code}, detail: {lit(detail)}, ready: {b(ready)}, tag: {tag}, error: {lit(error)}, result: {lit(source)}, held: {b(claims)})
"""
    return s
