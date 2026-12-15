"""Check decoded name boundaries, UTF-8 bytes, 64-bit counts and short loans."""

def expected(row):
    names = bytearray()
    words = []
    for name, arity in row["pairs"] or []:
        first = len(names)
        names.extend(bytes.fromhex(name))
        words.extend([first, len(names), arity])
    if row["error"] is None:
        return len(words)//3, names, words, len(names), len(words)
    size = len(row["roster"])//2
    return -2, names, words, size, size*3

def test_lines(i, row, literal):
    count, names, words, n, m = expected(row)
    lines = [f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel",
             f"\tvar buf: FixedArray[u8, {n+1}]=fixed_new()",
             f"\tvar pairs: FixedArray[u64, {m+1}]=fixed_new()",
             f"\tbuf[{n}]=97", f"\tpairs[{m}]=87",
             f"\tlet rows=at_selection_drawer_roster(s: {literal(row['roster'])}, edit names: buf.as_mut_slice(), edit pairs: pairs.as_mut_slice())",
             f"\tif rows!={count} or buf[{n}]!=97 or pairs[{m}]!=87: return false"]
    for j, x in enumerate(words):
        lines.append(f"\tif as_u32(pairs[{j}])!={x&0xffffffff} or as_u32(pairs[{j}]>>32)!={x>>32}: return false")
    if names:
        lines.append(f"\treturn base_compare(a: buf.as_slice().take({n}), b: {literal(names.hex())})==0\n")
    else:
        lines.append("\treturn true\n")
    return "\n".join(lines)

def c_bytes(data):
    return '"' + ''.join(f"\\x{n:02x}" for n in data) + '"'

def comparison(row):
    count, names, words, n, m = expected(row)
    raw = bytes.fromhex(row["roster"])
    lines = ["{", f"LaserSliceU8 raw={{(const uint8_t*){c_bytes(raw)},{len(raw)}}};",
             f"uint8_t buf[{n+1}];uint64_t pairs[{m+1}];"]
    def call(a, b, result):
        lines.extend([f"buf[{a}]=97;pairs[{b}]=87;",
            f"if(laser_at_selection_drawer_roster(raw,(LaserMutSliceU8){{buf,{a}}},"
            f"(LaserMutSliceU64){{pairs,{b}}},&end)||end!={result}||buf[{a}]!=97||pairs[{b}]!=87)return 1;"])
    if count > 0:
        if n:
            call(n-1,m,-1)
        call(n,m-1,-1)
    call(n,m,count)
    if words:
        lines.extend(["static const uint64_t want[]={"+",".join(f"{x}ULL" for x in words)+"};",
                      f"if(memcmp(pairs,want,sizeof(want))||memcmp(buf,{c_bytes(names)},{n}))return 1;"])
    return lines + ["}"]
