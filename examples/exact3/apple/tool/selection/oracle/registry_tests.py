"""Compare the entire registry packet with the original pair or rejection."""

def case(r):
    text = bytearray()
    ends = []
    for key in r["registry_case"]:
        text.extend(key.encode())
        ends.append(len(text))
    header = r["header"].encode()
    assert bool(header) != bool(r["error"])
    packet = len(header).to_bytes(4,"little") + header + r["swift"].encode() + r["error"].encode()
    return ends, text, packet

def test_lines(i, row, literal):
    ends, text, packet = case(row)
    n = len(packet)
    lines = [f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel",
             f"\tvar buf: FixedArray[u32, {max(1,len(ends))}]=fixed_new()"]
    for j, end in enumerate(ends):
        lines.append(f"\tbuf[{j}]={end}")
    lines.extend([f"\tlet ends=buf.as_slice().take({len(ends)})",
                  f"\tlet keys={literal(text.hex())}", f"\tlet want={literal(packet.hex())}",
                  f"\tvar short: FixedArray[u8, {n-1}]=fixed_new()",
                  f"\tvar dst: FixedArray[u8, {n+1}]=fixed_new()",
                  f"\tshort[0]=99",f"\tshort[{n-2}]=99",f"\tdst[{n}]=99"])
    args = ", ".join(f"{key}: {str(row[key]).lower()}" for key in ("accessible","kind","clock","account","borders"))
    call = f"at_selection_emit_registry(ends:, keys:, {args}, edit dst: "
    lines += [f"\tif {call}short.as_mut_slice())!=-{n}: return false",
              f"\tif short[0]!=99 or short[{n-2}]!=99: return false",
              f"\tif {call}dst.as_mut_slice())!={n}: return false",
              f"\treturn dst[{n}]==99 and dst.as_slice().eq_at(0, want)\n"]
    return "\n".join(lines)

def comparison(row):
    ends, text, packet = case(row)
    n = len(packet)
    offsets = ",".join(map(str,ends)) or "0"
    def lit(v):
        return '"' + "".join(f"\\x{x:02x}" for x in v) + '"'
    args = ",".join(str(int(row[k])) for k in ("accessible","kind","clock","account","borders"))
    call = "laser_at_selection_emit_registry(ends,keys," + args + ",(LaserMutSliceU8){dst,"
    return [f'{{static const uint32_t off[]={{{offsets}}};LaserSliceU32 ends={{off,{len(ends)}}};',
            f'LaserSliceU8 keys={{(const uint8_t*){lit(text)},{len(text)}}};int64_t count;uint8_t dst[{n+1}];',
            'memset(dst,99,sizeof dst);',
            f'if({call}{n-1}}},&count)||count!=-{n})return 1;',
            f'for(int i=0;i<={n};i++)if(dst[i]!=99)return 1;',
            f'if({call}{n}}},&count)||count!={n}||dst[{n}]!=99||memcmp(dst,{lit(packet)},{n}))return 1;}}']
