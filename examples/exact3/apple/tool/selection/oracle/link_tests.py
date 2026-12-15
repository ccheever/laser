"""Encode all eleven outputs and the classification request as independent checks."""
from pathlib import Path
import shutil
import functools
import json

OPENERS = ["exact_origin_view_open_clocked", "exact_origin_view_open_wall",
           "exact_origin_view_open_monotonic", "exact_origin_view_open"]
WORDS = ("meta", "sources", "resources", "slots", "units", "derives")
BYTES = ("nodes", "bindings", "pool", "spans", "text")

@functools.lru_cache(maxsize=1)
def spellings():
    # The full registry vectors enumerate the unmodified Rust NAMES
    # table. Do not infer the expected strings from the K declarations.
    with Path(__file__).with_name("vectors.jsonl").open() as f:
        all_keys={tuple(r["registry_case"]) for r in map(json.loads,f)
                  if len(r.get("registry_case", []))==13}
    names,=all_keys
    if len(set(names))!=13:
        raise ValueError("ambiguous link names")
    return names


def key_bytes(row):
    names=spellings()
    data=bytearray()
    ends=[]
    for item in row["rows"]:
        data.extend(names[item].encode())
        ends.append(len(data))
    return bytes(data),ends


def install_types(folder):
    shutil.copyfile(Path(__file__).resolve().parents[2] / "types.lsrk", folder / "types.lsrk")

def test_lines(index, row, literal):
    lines = [f"pub fn test_at_selection_{index}() -> bool:", "\tfacets fuel"]
    if "opener" in row:
        wall=str(row["wall"]).lower()
        elapsed=str(row["elapsed"]).lower()
        lines.append(f"\treturn at_selection_opener(wall: {wall}, elapsed: {elapsed})=={OPENERS.index(row['opener'])}\n")
        return "\n".join(lines)
    for key in BYTES:
        lines.append(f"\tlet {key}={literal(row[key])}")
    for key in WORDS:
        data = row[key]
        raw = b"".join(v.to_bytes(4, "little") for v in data)
        lines += [f"\tvar {key}_buf: FixedArray[u32, {max(len(data),1)}]=fixed_new()",
                  f"\tif not at_test_words(raw: {literal(raw.hex())}, edit words: {key}_buf.as_mut_slice()): return false",
                  f"\tlet {key}={key}_buf.as_slice().take({len(data)})"]
    args = "nodes:, bindings:, meta:, sources:, resources:, slots:, units:, derives:, pool:, spans:, text:, "
    args += "origin: " + str(row["origin"]).lower()
    def check(account, name, value):
        call = f"at_selection_scan_required_links({args}, account: {account}, edit result: {name}.as_mut_slice())"
        lines.append(f"\tif {call}!={value}: return false")
    if row["link_case"]=="empty":
        lines += ["\tvar short: FixedArray[u32, 10]=fixed_new()", "\tshort[0]=44"]
        check(0, "short", 2)
        lines.append("\tif short[0]!=44: return false")
    lines.append("\tvar got: FixedArray[u32, 11]=fixed_new()")
    lines.append("\tfor i in 0..<11: got[i]=77")
    check(0, "got", int(row["asked"]))
    if row["asked"]:
        lines += ["\tfor i in 0..<11:", "\t\tif got[i]!=77: return false"]
        check(1+int(row["account"]), "got", 0)
    for j, word in enumerate(row["result"]):
        lines.append(f"\tif got[{j}]!={word}: return false")
    lines += ["\tvar rows: FixedArray[u8, 13]=fixed_new()",
              f"\tif at_selection_required_rows(required: got.as_slice(), edit rows: rows.as_mut_slice())!={len(row['rows'])}: return false"]
    for j, item in enumerate(row["rows"]):
        lines.append(f"\tif rows[{j}]!={item}: return false")
    data,ends=key_bytes(row)
    n,size=len(ends),len(data)
    lines.extend([f"\tvar ends: FixedArray[u32, {n+1}]=fixed_new()",
                  f"\tvar keys: FixedArray[u8, {size+1}]=fixed_new()",
                  f"\tends[{n}]=91", f"\tkeys[{size}]=77",
                  f"\tif at_selection_link_keys(rows: rows.as_slice().take({n}), edit ends: ends.as_mut_slice().take_mut({n}), edit keys: keys.as_mut_slice().take_mut({size}))!={size}: return false",
                  f"\tif ends[{n}]!=91 or keys[{size}]!=77: return false",
                  f"\tif not keys.as_slice().eq_at(0,{literal(data.hex())}): return false"])
    for j,end in enumerate(ends):
        lines.append(f"\tif ends[{j}]!={end}: return false")
    return "\n".join(lines + ["\treturn true\n"])

def comparison(row):
    if "opener" in row:
        args = str(int(row["wall"])) + "," + str(int(row["elapsed"]))
        return [f"if(laser_at_selection_opener({args},&id)||id!={OPENERS.index(row['opener'])})return 1;"]
    lines = ["{ uint32_t got[12], status; for(int i=0;i<12;i++)got[i]=77;"]
    for key in BYTES:
        data = row[key]
        literal = "".join("\\x" + data[i:i+2] for i in range(0,len(data),2))
        lines.append(f'LaserSliceU8 {key}={{(const uint8_t*)"{literal}",{len(data)//2}}};')
    for key in WORDS:
        data = row[key]
        content = ",".join(str(v)+"u" for v in data) or "0"
        lines.append(f'static const uint32_t {key}_buf[]={{{content}}}; LaserSliceU32 {key}={{{key}_buf,{len(data)}}};')
    args = "nodes,bindings,meta,sources,resources,slots,units,derives,pool,spans,text," + str(int(row["origin"]))
    def check(account, length, value):
        lines.append(f"if(laser_at_selection_scan_required_links({args},{account},(LaserMutSliceU32){{got,{length}}},&status)||status!={value})return 1;")
        if value:
            lines.append("for(int i=0;i<12;i++) if(got[i]!=77) return 1;")
    check(0, 10, 2)
    check(0, 11, int(row["asked"]))
    if row["asked"]:
        check(1+int(row["account"]), 11, 0)
    for i, value in enumerate(row["result"]):
        lines.append(f"if(got[{i}]!={value})return 1;")
    lines.append("uint8_t ids[14];memset(ids,77,sizeof ids);")
    for a, b in [(11,12),(10,13)]:
        lines.append(f"if(laser_at_selection_required_rows((LaserSliceU32){{got,{a}}},(LaserMutSliceU8){{ids,{b}}},&id)||id!=UINT32_MAX)return 1;")
        lines.append("for(int j=0;j<14;j++) if(ids[j]!=77)return 1;")
    lines.append(f"if(laser_at_selection_required_rows((LaserSliceU32){{got,11}},(LaserMutSliceU8){{ids,13}},&id)||id!={len(row['rows'])})return 1;")
    for j, item in enumerate(row["rows"]):
        lines.append(f"if(ids[{j}]!={item})return 1;")
    data,ends=key_bytes(row)
    n,size=len(ends),len(data)
    lines.extend(["if(ids[id]!=77 || got[11]!=77)return 1;",
                  f"uint32_t ends[{n+1}]; uint8_t keys[{size+1}];",
                  f"ends[{n}]=91;keys[{size}]=77;"])
    def check(count,capacity,want):
        return (f"if(laser_at_selection_link_keys((LaserSliceU8){{ids,{n}}},"
                f"(LaserMutSliceU32){{ends,{count}}},(LaserMutSliceU8){{keys,{capacity}}},"
                f"&id)||id!={want})return 1;")
    if n:
        lines.extend([check(n-1,size,"UINT32_MAX"),check(n,size-1,"UINT32_MAX")])
    lines.extend([check(n,size,size),
                  f'if(ends[{n}]!=91||keys[{size}]!=77||memcmp(keys,"{data.decode()}",{size}))return 1;'])
    for j,end in enumerate(ends):
        lines.append(f"if(ends[{j}]!={end})return 1;")
    return lines+["}"]
