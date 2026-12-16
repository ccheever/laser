import json
from pathlib import Path

def extra(literal):
    rows=[json.loads(line) for line in Path("oracle/extra.jsonl").read_text().splitlines()]
    def b(s): return literal(s.encode())
    def flag(v): return str(v).lower()
    body=[]
    index=['pub fn test_lo_checks_ordered_index() -> bool:',
           '\tvar rows: FixedArray[u64,48]=fixed_new()',
           '\tvar text: FixedArray[u8,64]=fixed_new()']
    seen={}
    size=0
    for i,(tag,s,*rest) in enumerate(rows):
        if i%8==0:
            if i: body.append("\treturn true")
            body.append(f"pub fn test_lo_checks_vector_{i}() -> bool:")
            body.extend([f"\tvar {key}: FixedArray[{kind}, 64]=fixed_new()" for key,kind in [('dst','u8'),('words','u64')]])
        def require(expr):
            body.append(f"\tif not ({expr}): return false")
        if tag=="file":
            require(f"lo_checks_inspect(file: {b(s)}, raw: {b(rest[0])})=={rest[1]}")
        elif tag=="limit":
            data=rest[0]+"\n"*rest[1]
            require(f"(lo_checks_inspect(file: {b(s)}, raw: {b(data)})&15)=={rest[2]}")
        elif tag in ["reserved","path","digest"]:
            fn="exemption_path" if tag=="path" else tag
            require(f"lo_checks_{fn}({b(s)})=={flag(rest[0])}")
        elif tag=="under":
            require(f"lo_checks_under(path: {b(s)}, dir: {b(rest[0])})=={flag(rest[1])}")
        elif tag=="normalize":
            n=-1 if rest[0] is None else len(rest[0].encode())
            require(f'lo_checks_target(file: b"x", dir: b"", value: {b(s)}, mode: 1, edit dst: dst.as_mut_slice())=={n}')
            if n>0: require(f"dst.as_slice().eq_at(0,{b(rest[0])})")
        elif tag=="diff" or tag=="include":
            if tag=="diff":
                n,expected=rest
                require(f"lo_checks_additions(diff: {b(s)}, edit rows: words.as_mut_slice())=={n}")
            else:
                captures=rest[0]
                require(f"lo_checks_includes(s: {b(s)}, edit rows: words.as_mut_slice())=={len(captures)}")
                expected=[x for line,mode,start,count in captures for x in [line,mode,(start<<32)|count]]
            for j,value in enumerate(expected): require(f"words[{j}]=={value}")
        elif tag=="changes":
            for j in range(8): body.append(f"\twords[{j}]={j+1}")
            require(f"lo_checks_format(swift: {flag(s)}, diff: {b(rest[0])}, added: words.as_slice().take(8), edit hits: dst.as_mut_slice())=={sum(rest[1])}")
            for j,value in enumerate(rest[1]): require(f"dst[{j}]=={value}")
        elif tag=="privacy":
            require(f"lo_checks_privacy(line: {b(s)}, edit scratch: dst.as_mut_slice())=={rest[0]}")
            require(f"lo_checks_author({b(s)})=={rest[1]}")
        elif tag=="index":
            slot,entries=rest
            if s not in seen:
                seen[s]=(size<<32)|len(s.encode())
                size+=len(s.encode())
            index.append(f'\tif lo_checks_insert(edit rows: rows.as_mut_slice(), edit text: text.as_mut_slice(), key: {b(s)})!={slot}: return false')
            index.append(f'\tif rows[0]!={len(entries)} or rows[1]!={size}: return false')
            for j,(key,value) in enumerate(entries):
                index.append(f'\tif rows[{2+2*j}]!={seen[key]} or rows[{3+2*j}]!={value}: return false')
                index.append(f'\tif lo_checks_find(rows: rows.as_slice(), text: text.as_slice(), key: {b(key)})!={value}: return false')
            body.extend(["\twords[0]=0","\twords[1]=0"])
            require(f'lo_checks_find(rows: words.as_slice().take(2), text: b"", key: {b(s)})==0xffffffff')
        elif tag=="owner":
            body.extend(["\twords[0]=3","\twords[1]=12884901893"])
            require(f'lo_checks_unowned(paths: words.as_slice().take(2), text: b"srclib/x", file: {b(s)})=={rest[0]}')
        elif tag in ["scope","key"]:
            body.append(f"\tvar tmp{i}: FixedArray[u8,256]=fixed_new()")
            if tag=="scope":
                t=s+rest[0]
                require(f"lo_checks_scope(text: {b(t)}, split: {len(s.encode())}, edit scratch: tmp{i}.as_mut_slice(), edit hex: dst.as_mut_slice())=={16+len(t.encode())}")
            else:
                t=s
                count=len(rest[0])
                need=len(s)
                for j,(name,fingerprint) in enumerate(rest[0]):
                    for idx,v in [(j,name),(j+count,fingerprint)]:
                        body.append(f"\twords[{idx}]={(len(t)<<32)|len(v)}")
                        t+=v
                    need+=len(fingerprint)
                require(f"lo_checks_key(text: {b(t)}, identity: {len(s)}, names: words.as_slice().take({count}), prints: words.as_slice().tail({count}).take({count}), edit scratch: tmp{i}.as_mut_slice(), edit hex: dst.as_mut_slice())=={need}")
            require(f"dst.as_slice().eq_at(0,{b(rest[1])})")
        elif tag=="hash":
            require(f"lo_checks_hash(data: {b(s)}, edit hex: dst.as_mut_slice())")
            require(f"dst.as_slice().eq_at(0,{b(rest[0])})")
            require(f"lo_checks_pack_valid(data: {b(s)}, digest: {b(rest[0].upper())})")
        else: raise ValueError(tag)
    body.append("\treturn true")
    index.append("\treturn true")
    return "\n".join(body+index)+"\n"+Path("oracle/state.lsrk").read_text()+Path("oracle/index.lsrk").read_text(),len(rows)
