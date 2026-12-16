import json
from pathlib import Path

def extra(literal):
    rows=[json.loads(line) for line in Path("oracle/extra.jsonl").read_text().splitlines()]
    def b(s): return literal(s.encode())
    def flag(v): return str(v).lower()
    body=[]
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
        elif tag=="hash":
            require(f"lo_checks_hash(data: {b(s)}, edit hex: dst.as_mut_slice())")
            require(f"dst.as_slice().eq_at(0,{b(rest[0])})")
            require(f"lo_checks_pack_valid(data: {b(s)}, digest: {b(rest[0].upper())})")
        else: raise ValueError(tag)
    body.append("\treturn true")
    return "\n".join(body)+"\n"+Path("oracle/state.lsrk").read_text(),len(rows)
