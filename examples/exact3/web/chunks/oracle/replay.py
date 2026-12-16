from pathlib import Path
import sys

def literal(data):
    return 'b"' + ''.join(chr(c) if 32<=c<127 and c not in (34,92) else f'\\x{c:02x}' for c in data) + '"'

def ratchets():
    head, *rows = Path("oracle/ratchets.txt").read_text().splitlines()
    context, hoist, ratio, spec = head.split()
    print("pub fn test_web_chunks_constants() -> bool:")
    print(f'\treturn WEB_CONTEXT.len=={len(context)} and WEB_CONTEXT.eq_at(0,b"{context}") and WEB_HOIST_THRESHOLD_BYTES=={hoist} and WEB_MAX_BODY_SPAN_RATIO_PERCENT=={ratio} and WEB_MAX_SPECIALIZED_BODY_BYTES=={spec}')
    for i, line in enumerate(rows):
        chunk, rc, *args = map(int,line.split())
        flags, sizes = bytes(args[4::2]), args[5::2]
        print(f"pub fn test_web_chunks_ratio_{i}() -> bool:")
        print(f"\tvar sizes: FixedArray[u64,{max(1,len(sizes))}]=fixed_new()")
        print("\tvar err: FixedArray[u64,4]=fixed_new()")
        for j, v in enumerate(sizes):
            print(f"\tsizes[{j}]={v}")
        print(f"\tlet rc=web_check_chunk_ratchets(chunk: {chunk}, nested: {literal(flags)}, sizes: sizes.as_slice().take({len(sizes)}), edit error: err.as_mut_slice())")
        print(f"\treturn rc=={rc}" + ''.join(f' and err[{j}]=={v}' for j,v in enumerate(args[:4])))
    print(Path("oracle/ratchets.lsrk").read_text())

if __name__ == "__main__":
    ratchets()

def vectors():
    import json
    print(Path("oracle/policy.lsrk").read_text())
    for i,line in enumerate(Path("oracle/vectors.txt").read_text().splitlines()):
        op,data,rows,flags,rc,text,index=json.loads(line)
        s=literal(bytes.fromhex(data))
        print(f"pub fn test_web_chunks_{op}_{i}() -> bool:")
        print(f"\tvar dst: FixedArray[u8,{max(256 if op=='docs' and rc<0 else 1,len(text.encode()))}]=fixed_new()")
        if op in ("docs","scan"):
            documents(op,s,rows,flags,rc,text,index)
            continue
        if op in ("url","inline"):
            name="web_digest" if op=="url" else "web_inline_digest"
            call=f"{name}(bytes: {s}, "
        else:
            print(f"\tvar rows: FixedArray[u32,{max(1,len(rows))}]=fixed_new()")
            for j,v in enumerate(rows):
                print(f"\trows[{j}]={v}")
            scripts,styles,allow,wasm,workers=flags
            name={"base":"","connect":"_with_connect","v2":"_v2"}[op]
            call=f"web_build_document_csp{name}(store: {s}, rows: rows.as_slice().take({len(rows)}), "
            if op!="base":call+=f"scripts: {scripts}, "
            if op=="v2":call+=f"styles: {styles}, allow_self: {allow}, "
            call+=f"wasm: {wasm}, workers: {workers}, "
        if rc>0:
            print(f"\tif {call}edit dst: dst.as_mut_slice().take_mut({rc-1}))!=-1: return false")
        print(f"\tlet rc={call}edit dst: dst.as_mut_slice())")
        print(f"\treturn rc=={rc}"+(f" and dst.as_slice().eq_at(0,{literal(text.encode())})" if rc>0 else ""))

def documents(op,s,rows,flags,rc,text,index):
    literal_out=literal(text.encode())
    print(f"\tvar index: FixedArray[u32,{max(1,len(index),len(rows)//3)}]=fixed_new()")
    print("\tvar info: FixedArray[u32,3]=fixed_new()")
    if op=="scan":
        call=f"web_inline_scripts(html: {s}, edit spans: index.as_mut_slice()"
        if index:
            print(f"\tif {call}.take_mut({len(index)-1}))!=-1: return false")
        print(f"\tlet rc={call})")
    else:
        print(f"\tvar rows: FixedArray[u32,{max(1,len(rows))}]=fixed_new()")
        for j,v in enumerate(rows):
            print(f"\trows[{j}]={v}")
        call=f"web_policies(store: {s}, rows: rows.as_slice().take({len(rows)}), verified: {flags[0]}, wasm: {flags[1]}, edit dst: dst.as_mut_slice()"
        end=", edit index: index.as_mut_slice(), edit info: info.as_mut_slice())"
        if rc>0:
            print(f"\tif {call}.take_mut({len(text.encode())-1}){end}!=-1: return false")
        print(f"\tlet rc={call}{end}")
    print(f"\tif rc!={rc}: return false")
    if rc<0:
        file='b""'
        if op=="docs":
            print("\tlet at=info[0]*9")
            print(f"\tlet store={s}")
            file="store.tail(rows[at]).take(rows[at+1])"
        print(f"\tlet n=web_chunks_message(code: rc, file: {file}, valid: info[1], length: info[2], edit dst: dst.as_mut_slice())")
        print(f"\treturn n=={len(text.encode())} and dst.as_slice().eq_at(0,{literal_out})")
    else:
        for i,v in enumerate(index):print(f"\tif index[{i}]!={v}: return false")
        print(f"\treturn dst.as_slice().eq_at(0,{literal_out})")

def closures():
    import json
    print(Path("oracle/closure.lsrk").read_text())
    for i,line in enumerate(Path("oracle/closure.txt").read_text().splitlines()):
        op,data,rows,rc,text,index=json.loads(line)
        s=literal(data.encode())
        print(f"pub fn test_web_chunks_{op}_{i}() -> bool:")
        print(f"\tvar dst: FixedArray[u8,{max(1,len(text.encode()))}]=fixed_new()")
        print(f"\tlet store={s}")
        if op!="session":
            print(f"\tvar rows: FixedArray[u32,{max(1,len(rows))}]=fixed_new()")
            for j,v in enumerate(rows):
                print(f"\trows[{j}]={v}")
        if op=="close":
            print(f"\tvar ends: FixedArray[u32,{max(2,len(rows)//2)}]=fixed_new()")
            if i==1:
                print("\tlet extra=web_chunks_extra(store:, rows: rows.as_slice())")
            call="web_close_templates(store:, rows: rows.as_slice(), edit dst: dst.as_mut_slice()"
            end=", edit ends: ends.as_mut_slice())"
        elif op=="helpers":
            call=f"web_missing_session_helpers(store:, length: {index[0]}, required: rows.as_slice().take({len(rows)}), edit dst: dst.as_mut_slice()"
            end=")"
        else:
            call="web_session_names(session: store, edit dst: dst.as_mut_slice()"
            end=")"
        if rc>0:
            print(f"\tif {call}.take_mut({rc-1}){end}!=-1: return false")
        print(f"\tlet rc={call}{end}")
        print(f"\tif rc!={rc}: return false")
        if rc<0:
            name='b""' if rc!=-11 else 'store.tail(ends[0]).take(ends[1])'
            print(f"\tif web_chunks_closure_message(code: rc, name: {name}, edit dst: dst.as_mut_slice())!={len(text.encode())}: return false")
        elif op=="close":
            for j,v in enumerate(index):
                extra="+extra" if i==1 and j==0 else ""
                print(f"\tif ends[{j}]{extra}!={v}: return false")
        print(f"\treturn dst.as_slice().eq_at(0,{literal(text.encode())})")
    print("pub fn test_web_chunks_reference_ceiling() -> bool:")
    print(f"\treturn web_chunks_ceiling({literal(bytes.fromhex(Path('oracle/ceiling.txt').read_text()))})")
    print("pub fn test_web_chunks_ceiling() -> bool:")
    print(f"\treturn web_chunks_ceiling({literal(Path('chunk_api.lsrk').read_bytes())})")

def semantic():
    import json
    print(Path("oracle/semantic.lsrk").read_text())
    for i,line in enumerate(Path("oracle/semantic.txt").read_text().splitlines()):
        op,data,rows,rc,text,index=json.loads(line)
        size=len(text.encode())
        print(f"pub fn test_web_chunks_resolve_{op}_{i}() -> bool:")
        print(f"\tlet store={literal(data.encode())}")
        print(f"\tvar rows: FixedArray[u32,{len(rows)}]=fixed_new()")
        for j,v in enumerate(rows):
            if v: print(f"\trows[{j}]={v}")
        print(f"\tvar dst: FixedArray[u8,{max(1,size)}]=fixed_new()")
        print(f"\tvar ends: FixedArray[u32,{1+index[0] if index else 1}]=fixed_new()")
        call=f"web_chunks_resolve(op: {op}, store:, rows: rows.as_slice(), edit dst: dst.as_mut_slice()"
        tail=", edit ends: ends.as_mut_slice()"
        if index: print(f"\tif {call}{tail}.take_mut({index[0]}))!=-1: return false")
        if size: print(f"\tif {call}.take_mut({size-1}){tail})!=-1: return false")
        print(f"\tif {call}{tail})!={rc}: return false")
        if rc>=0:
            for j,v in enumerate(index):print(f"\tif ends[{j}]!={v}: return false")
        print(f"\treturn dst.as_slice().eq_at(0,{literal(text.encode())})")
