"""Project committed Rust field observations onto the scalar K ABI."""

def typed_case(row, literal, binary):
    name = row[0]
    if name == "packet":
        _,tag,id,rank,level,text,fields,want_rank,want_level=row
        data="".join(fields)
        ends=[len("".join(fields[:i]).encode()) for i in range(1,7)]
        checks=" and ".join(f"f[{i}]=={x}" for i,x in enumerate(ends+[want_rank,want_level]))
        n=len(data.encode())
        return f"""\tvar d: FixedArray[u8,{n}]=fixed_new()
\tvar f: FixedArray[u32,8]=fixed_new()
\tlet n=at_failure_packet(tag: {tag}, id: {literal(id)}, text: {literal(text)}, class_id: {rank}, severity: {level}, edit fields: f.as_mut_slice(), edit d: d.as_mut_slice())
\treturn n=={n} and {checks} and d.as_slice().eq_at(0,{literal(data)})
"""
    if name=="compile":
        _,raw,words,debug,expected=row
        typ="u32"
        prefix=f"at_compile_format(s: {binary(raw)}, words: w.as_slice(), debug: {str(debug).lower()}, "
        extra=""
    elif name=="list":
        _,tag,raw,words,expected,count=row
        typ="u64"
        call=f"at_failure_list(tag: {tag}, bytes: {binary(raw)}, rows: w.as_slice().take({len(words)}), render: "
        prefix=call+"true, "
        extra=f"\tif {call}false, edit d: d.as_mut_slice())!={count}: return false\n"
    else:
        raise ValueError(name)
    n=len(expected.encode())
    body=f"\tvar d: FixedArray[u8,{max(1,n)}]=fixed_new()\n\tvar w: FixedArray[{typ},{max(1,len(words))}]=fixed_new()\n"
    body+="".join(f"\tw[{i}]={x}\n" for i,x in enumerate(words))
    # Every shorter window is refused, never trapped or partly published.
    short=f"\tfor k in 0..<{n}:\n\t\tif {prefix}edit d: d.as_mut_slice().take_mut(k))!=OP_BAD: return false\n" if n else ""
    return body+extra+short+f"\tlet n={prefix}edit d: d.as_mut_slice())\n\treturn n=={n} and d.as_slice().eq_at(0,{literal(expected)})\n"
