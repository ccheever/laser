"""Compare accepted root IDs with the complete original vector lowerer."""
from roster_tests import c_bytes

BYTES=("nodes","bindings","code","spans","text")
WORDS=("derives","theme","regions")

def workspace(row):
    n=len(row["nodes"])//66
    room=2048 if len(row["text"])>1024 else 512
    return {"edges":3*n,"offsets":n+1,"children":n,"roots":n,"tmp":n,
            "a":room,"b":room,"tape":room}


def test_lines(i,r,literal):
    lines=[f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel"]
    for k in BYTES:
        lines.append(f"\tlet {k}={literal(r[k])}")
    for k in WORDS:
        blob=b"".join(n.to_bytes(4,"little") for n in r[k])
        lines.extend([f"\tvar {k}_buf: FixedArray[u32, {max(1,len(r[k]))}]=fixed_new()",
                      f"\tif not at_test_words(raw: {literal(blob.hex())}, edit words: {k}_buf.as_mut_slice()): return false",
                      f"\tlet {k}={k}_buf.as_slice().take({len(r[k])})"])
    args=["nodes:","bindings:","derives:","pool: code","spans:","text:","theme:","parents: regions"]
    for k,n in workspace(r).items():
        lines.append(f"\tvar {k}: FixedArray[u32, {max(1,n)}]=fixed_new()")
        args.append(f"edit {k}: {k}.as_mut_slice().take_mut({n})")
    lines.append("\tlet count=at_selection_svg_roots("+", ".join(args)+")")
    lines.append(f"\tif count!={len(r['svg_roots'])}: return false")
    for j,site in enumerate(r["svg_roots"]):
        lines.append(f"\tif roots[{j}]!={site}: return false")
    return "\n".join(lines+["\treturn true\n"])


def comparison(r):
    lines=["{"]
    for k in BYTES:
        b=bytes.fromhex(r[k])
        lines.append(f'LaserSliceU8 {k}={{(const uint8_t*){c_bytes(b)},{len(b)}}};')
    for k in WORDS:
        items=",".join(str(n)+"u" for n in r[k]) or "0"
        lines.extend([f"static const uint32_t {k}_buf[]={{{items}}};",
                      f"LaserSliceU32 {k}={{{k}_buf,{len(r[k])}}};"])
    work=workspace(r)
    for k,n in work.items():
        lines.append(f"uint32_t {k}[{n+1}];{k}[{n}]=89;")
    def call(short):
        args=["nodes","bindings","derives","code","spans","text","theme","regions"]
        for k,n in work.items():
            size=str(n-1 if k==short else n) if k not in ("a","b","tape") else "room"
            args.append(f"(LaserMutSliceU32){{{k},{size}}}")
        return "laser_at_selection_svg_roots("+",".join(args)+",&id)"
    lines.append("uint32_t room=0;")
    if work["roots"]:
        for k in ("edges","offsets","children","roots","tmp"):
            lines.append(f"if({call(k)}||id!=UINT32_MAX)return 1;")
    lines.extend(["for(;;){",f"if({call(None)})return 1;","if(id!=UINT32_MAX-1)break;",
                  "if(room=="+str(work["a"])+")return 1;room=room?2*room:1;}",
                  f"if(id!={len(r['svg_roots'])})return 1;"])
    for j,site in enumerate(r["svg_roots"]):
        lines.append(f"if(roots[{j}]!={site})return 1;")
    for k,n in work.items():
        lines.append(f"if({k}[{n}]!=89)return 1;")
    return lines+["}"]
