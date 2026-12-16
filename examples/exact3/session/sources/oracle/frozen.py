"""Project each stock Identity and its post-state without emulating the shift."""
import json
from pathlib import Path
import struct


def lit(s):
    if isinstance(s,str):
        s=s.encode()
    return 'b"'+''.join(f'\\x{x:02x}' for x in s)+'"'


def rows(obj):
    return [obj,obj["call"],*obj["enclosing"]]


def words(values):
    return lit(b''.join(struct.pack("<I",v) for v in values))


def shift(row):
    _,a,b,start,end,reverse,before,after,old,new,error=row
    buf=bytearray()
    inputs=[]
    outputs=[]
    def put(s):
        p=len(buf)
        buf.extend(s.encode())
        return [p,len(buf)-p]
    for src,dst in zip(rows(old),rows(new)):
        x=src["place"]
        y=dst["place"]
        inputs+=put(x["file"])+put(src["revision"])+[x["start"],x["end"],0]
        outputs+=[y["start"],y["end"],int("slice" not in dst)]+put(dst["revision"])
    e=error or dict(file="",from_revision="",to_revision="")
    if error:
        assert e["reason"]=="selection.stale"
    return (f'return ses_source_case(a: {lit(a)}, b: {lit(b)}, before: {lit(before)}, after: {lit(after)}, '
            f'first: {start}, last: {end}, reverse: {str(reverse).lower()}, data: {lit(buf)}, input: {words(inputs)}, '
            f'output: {words(outputs)}, stale: {str(bool(error)).lower()}, rejected: {lit(e["file"])}, '
            f'from_rev: {lit(e["from_revision"])}, to_rev: {lit(e["to_revision"])})')


def replay():
    s=Path("oracle/replay.lsrk").read_text()
    graph=[]
    for i,raw in enumerate(Path("oracle/vectors.jsonl").read_text().splitlines()):
        row=json.loads(raw)
        kind=row[0]
        if kind=="identity":
            _,text,found,err=row
            node=found["node"]
            item=found["site"].get("instance",{})
            b=lambda x:str(x is not None).lower()
            code=(f'return ses_mounted_case(text: {lit(text)},file: {lit(found["file"])},'
                  f'keys: {b(node.get("keys"))},has_use: {b(node.get("use_id"))},use_id: {node.get("use_id",0)},'
                  f'instance: {b(item.get("use_id"))},site_id: {item.get("use_id",0)},has_file: {b(item.get("file"))},'
                  f'caller: {lit(item.get("file",""))},expected: {lit(err or "")})')
        elif kind=="manifest":
            _,text,expected=row
            code=(f'var dst: FixedArray[u8, {max(1,len(text))}]=fixed_new()\n'
                  f'\tlet n=ses_sources_manifest(text: {lit(bytes(text))},edit dst: dst.as_mut_slice())\n')
            if expected is None:
                code+='\treturn n== -1'
            else:
                code+=f'\treturn n=={len(expected.encode())} and dst.as_slice().eq_at(0,{lit(expected)})'
        elif kind=="position":
            _,name,line,col,expected=row
            code=(f'var dst: FixedArray[u8,{len(expected.encode())}]=fixed_new()\n'
                  f'\tlet n=ses_sources_position(file: {lit(name)},line: {line},col: {col},edit dst: dst.as_mut_slice())\n'
                  f'\treturn n=={len(expected.encode())} and dst.as_slice().eq_at(0,{lit(expected)})')
        elif kind=="mounted":
            _,col,issued,present=row
            code=(f'let requested=ses_provenance_request(has_column: {str(col is not None).lower()}, column: {col or 0})\n'
                  f'\treturn requested=={col if col is not None else -1} and ses_src_mounted_trace(column: requested,issued: {str(issued).lower()},present: {str(present).lower()})' )
        elif kind=="callers":
            _,paths,result=row
            ends=[]
            data=bytearray()
            for j,(path,(start,end)) in enumerate(paths):
                data+=bytes(path)
                ends.append(len(data))
                if result is not None:
                    assert result[j]==dict(file=bytes(path).decode(),start=start,end=end)
            if result is not None:
                assert len(paths)==len(result)
            code=f'var ends: FixedArray[u32, {max(1,len(ends))}]=fixed_new()\n'
            for j,off in enumerate(ends):
                code+=f'\tends[{j}]={off}\n'
            code+=f'\treturn ses_provenance_callers(paths: {lit(data)},ends: ends.as_slice().take({len(ends)}))=={str(result is not None).lower()}'
        elif kind=="check":
            _,saved,content,edited,error=row
            code=(f'return ses_checkpoint_case(saved: {lit(saved)}, current: {lit(bytes(content))}, edited: {lit(edited or "")}, '
                  f'has_edit: {str(edited is not None).lower()}, expected: {lit(error or "")})')
        elif kind=="range":
            _,text,line,col,end,(x,y)=row
            code=('var pair: FixedArray[u32, 3]=fixed_new()\n'
                  f'\tif not ses_shift_range(text: {lit(text)}, line: {line}, col: {col}, end_col: {end}, edit dst: pair.as_mut_slice()): return false\n'
                  f'\treturn pair[0]=={x} and pair[1]=={y}')
        elif kind=="shift":
            code=shift(row)
        else:
            if kind=="pin":
                _,text,saved,pinned,rev,publication=row
                assert pinned is None and saved==text
                name="app.contract"
                err=""
                graph+=['var t: FixedArray[u32, 96]=fixed_new()','var pool: FixedArray[u8, 1024]=fixed_new()',
                    'if ses_sources_include(builtin: false, pinned: true, only: false, contract: true): return false',
                    'if not ses_sources_include(builtin: false, pinned: false, only: false, contract: true): return false']
            else:
                assert kind=="accept"
                _,name,text,rev,publication,saved,err=row
                assert text==saved
            graph.append(f'if not ses_source_insert_case(edit rows: t.as_mut_slice(), edit data: pool.as_mut_slice(), name: {lit(name)}, text: {lit(text)}, expected: {lit(rev)}, verify: {lit(err)}, contract: {str(name.endswith(".contract")).lower()}): return false')
            graph.append(f'if not ses_src_label(t: t.as_slice(),pool: pool.as_slice(),expected: {lit(publication)}): return false')
            continue
        s+=f'\npub fn test_ses_{kind}_{i}() -> bool:\n\t{code}\n'
    s+='\npub fn test_ses_pinned_graph() -> bool:\n\t'+'\n\t'.join(graph+['return true'])+'\n'
    return s
