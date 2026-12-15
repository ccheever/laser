"""Check raw row projection against independent Plan::each_code output."""


def boundaries():
    # Two rows in every code-bearing table, with distinct nontrivial
    # offsets and lengths. Exercise field-major order even in a table
    # absent from every linked application.
    values = []
    expected = []
    counts = []
    for table, fields in enumerate((1, 1, 1, 1, 2, 8, 2, 1, 1, 1, 2)):
        counts.append(2)
        def pair(row, field):
            n = 256 * table + 16 * row + field
            return [0xffffffff - n, 0x80000000 + n]
        for row in range(2):
            for field in range(fields):
                values.extend(pair(row, field))
        for field in range(fields):
            for row in range(2):
                expected.extend(pair(row, field))
    return dict(unit_counts=counts, unit_columns=values, unit_answer=expected)


def test_lines(i, row, literal):
    count = len(row["unit_counts"])
    n = len(row["unit_columns"])
    assert count == 11 and n == len(row["unit_answer"])
    lines = [f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel"]
    for name, key in (("counts","unit_counts"), ("cols","unit_columns"), ("want","unit_answer")):
        values = row[key]
        blob = b"".join(value.to_bytes(4,"little") for value in values)
        lines.extend([f"\tvar {name}_buf: FixedArray[u32, {len(values)+1}]=fixed_new()",
                      f"\tif not at_test_words(raw: {literal(blob.hex())}, edit words: {name}_buf.as_mut_slice()): return false",
                      f"\tlet {name}={name}_buf.as_slice().take({len(values)})"])
    lines.extend([f"\tvar result: FixedArray[u32, {n+1}]=fixed_new()",
                  "\tresult[0]=29",f"\tresult[{n}]=29"])
    def check(a, b, size, expected):
        lines.append(f"\tif at_selection_code_pairs(counts: {a}, columns: {b}, edit dst: result.as_mut_slice().take_mut({size}))!={expected}: return false")
    check("counts.take(10)", "cols", n, "PLAN_NONE")
    check("counts_buf.as_slice()", "cols", n, "PLAN_NONE")
    check("counts", "cols_buf.as_slice()", n+1, "PLAN_NONE")
    if n:
        check("counts", f"cols.take({n-1})", n, "PLAN_NONE")
        check("counts", "cols", n-1, "PLAN_NONE")
    lines.append(f"\tif result[0]!=29 or result[{n}]!=29: return false")
    check("counts","cols",n,n)
    if n:
        lines.extend([f"\tfor j in 0..<{n}:", "\t\tif result[j]!=want[j]: return false"])
    lines.append(f"\treturn result[{n}]==29\n")
    return "\n".join(lines)


def comparison(row):
    n = len(row["unit_columns"])
    lines=["{"]
    for name, key in (("counts","unit_counts"), ("cols","unit_columns"), ("want","unit_answer")):
        values = ",".join(f"{v}u" for v in row[key]+[0])
        lines.append(f"uint32_t {name}[]={{{values}}};")
    lines.extend([f"uint32_t result[{n+1}]; memset(result,0x65,sizeof result);",
                  f"LaserMutSliceU32 dst={{result,{n}}};",
                  f"LaserSliceU32 a={{counts,11}}, b={{cols,{n}}};",
                  "if(laser_at_selection_code_pairs((LaserSliceU32){counts,10},b,dst,&id)||id!=UINT32_MAX)return 1;",
                  "if(laser_at_selection_code_pairs((LaserSliceU32){counts,12},b,dst,&id)||id!=UINT32_MAX)return 1;",
                  f"if(laser_at_selection_code_pairs(a,(LaserSliceU32){{cols,{n+1}}},(LaserMutSliceU32){{result,{n+1}}},&id)||id!=UINT32_MAX)return 1;",
                  "for(int k=0;k<11;k++){uint32_t save=counts[k];counts[k]=UINT32_MAX;",
                  "if(laser_at_selection_code_pairs(a,b,dst,&id)||id!=UINT32_MAX)return 1;counts[k]=save;}"])
    if n:
        lines.extend([f"if(laser_at_selection_code_pairs(a,(LaserSliceU32){{cols,{n-1}}},dst,&id)||id!=UINT32_MAX)return 1;",
                      f"if(laser_at_selection_code_pairs(a,b,(LaserMutSliceU32){{result,{n-1}}},&id)||id!=UINT32_MAX)return 1;"])
    lines.extend([f"for(int k=0;k<={n};k++)if(result[k]!=0x65656565)return 1;",
                  f"if(laser_at_selection_code_pairs(a,b,dst,&id)||id!={n}||memcmp(result,want,{n*4})||result[{n}]!=0x65656565)return 1;", "}"])
    return lines
