"""Eviction outcomes are harvested by inspecting the directory after Rust prune."""


def case(i,r):
    rows=r["rows"]
    n=len(rows)
    cap=max(1,n)
    names="".join(row[0] for row in rows)
    assert len(names)==64*n and all(c in "0123456789abcdefABCDEF" for c in names)
    lines=[f"pub fn test_at_store_prune_{i}() -> bool:","\tfacets fuel",f'\tlet names=b"{names}"']
    for column,kind in [("seconds",64),("nanos",32),("sizes",64),("slots",32),("keys",64),("ranks",32),("tmp",32),("removed",8)]:
        lines.append(f"\tvar {column}: FixedArray[u{kind}, {cap+1}]=fixed_new()")
    if n:
        lines.append(f"\tfor j in 0..<{n}:")
        for j,(column,kind) in enumerate([("seconds",64),("nanos",32),("sizes",64)],1):
            values=[(row[j] or 0)%(1<<kind) for row in rows]
            lines.append(f"\t\t{column}[j]={values[0]}")
        lines.append("\t\tremoved[j]=0")
        for j,(column,kind) in enumerate([("seconds",64),("nanos",32),("sizes",64)],1):
            for k,row in enumerate(rows):
                if row[j]!=rows[0][j]:
                    lines.append(f"\t{column}[{k}]={(row[j] or 0)%(1<<kind)}")
    for k in r['removed']:
        lines.append(f"\tremoved[{k}]=1")
    for field in ['slots','keys','ranks','tmp']:
        lines.append(f"\t{field}[{n}]=37")
    lines.append(f"\tlet count=at_store_prune(names:, seconds: seconds.as_slice().take({n}), nanos: nanos.as_slice().take({n}), sizes: sizes.as_slice().take({n}), incoming: {r['incoming']}, budget: {r['budget']}, edit slots: slots.as_mut_slice().take_mut({n}), edit keys: keys.as_mut_slice().take_mut({n}), edit ranks: ranks.as_mut_slice().take_mut({n}), edit tmp: tmp.as_mut_slice().take_mut({n}))")
    lines.append(f"\tif count!={len(r['removed'])}: return false")
    if r["removed"]:
        lines.extend([f"\tfor j in 0..<{len(r['removed'])}:", "\t\tlet k=slots[j]",
                      f"\t\tif k>={n} or removed[k]!=1: return false","\t\tremoved[k]=0"])
    lines.append(f"\treturn slots[{n}]==37 and keys[{n}]==37 and ranks[{n}]==37 and tmp[{n}]==37\n")
    return "\n".join(lines)


def boundaries():
    lines=["pub fn test_at_store_stat_protocol() -> bool:", "\tfacets fuel",
           '\tlet key=b"'+'a'*64+'"']
    for archive,modified,status in [(0,0,1),(1,0,2),(2,0,2),(3,0,5),(1,1,3),(2,1,4),
                                     (1,2,5),(2,2,5),(1,3,5),(2,3,5)]:
        lines.append(f"\tif at_store_stat(name: key, archive_status: {archive}, modified_status: {modified})!={status}: return false")
    lines.append('\treturn at_store_stat(name: b".pending", archive_status: 0, modified_status: 0)==0\n')
    yield "\n".join(lines)
    lines=["pub fn test_at_store_bad_columns() -> bool:", "\tfacets fuel",
           '\tlet names=b"'+'a'*128+'"']
    for column,kind in [("seconds",64),("nanos",32),("sizes",64),("slots",32),("keys",64),("ranks",32),("tmp",32)]:
        lines.append(f"\tvar {column}: FixedArray[u{kind}, 3]=fixed_new()")
        lines.append(f"\t{column}[0]=91")
    for ident,length in [(0,63),(0,128),(1,0),(1,2),(2,0),(2,2),(3,2),(4,0),(5,0),(6,0),(7,0)]:
        cuts=[64,1,1,1,1,1,1,1]
        cuts[ident]=length
        parts=[f"names: names.take({cuts[0]})"]
        for i,key in enumerate(("seconds","nanos","sizes"),1):
            parts.append(f"{key}: {key}.as_slice().take({cuts[i]})")
        parts.extend(["incoming: 1","budget: 0"])
        for i,key in enumerate(("slots","keys","ranks","tmp"),4):
            parts.append(f"edit {key}: {key}.as_mut_slice().take_mut({cuts[i]})")
        lines.append("\tif at_store_prune("+", ".join(parts)+")!=-1: return false")
    lines.append("\treturn slots[0]==91 and keys[0]==91 and ranks[0]==91 and tmp[0]==91\n")
    yield "\n".join(lines)
