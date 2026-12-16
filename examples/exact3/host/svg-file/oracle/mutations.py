"""One isolated mutant per test. Share unchanged callees to bound build cost."""
import re

# Function, edit and the test that must fail. All cases also run unedited.
seeds = [
    ("svg_present", "bits)/100.0", "bits)*0.01", "audit_0"),
    ("svg_pixels", "n<0.0", "n<=0.0", "audit_1"),
    ("svg_entity", "if x>1114111:", "if false:", "xml_entity_range"),
    ("svg_read", "b<a", "b<=a", "size_spans"),
    ("svg_read", "d<c", "d<=c", "size_spans"),
    ("svg_read", "seen==SVG_NONE", "false", "size_spans"),
    ("svg_view_box", "s.tail(a))\n\t\tif val.status==0:", "s.tail(a))\n\t\tif true:", "size_spans"),
    ("svg_diagnostic_len", "len>as_u64", "len>=as_u64", "xml_diagnostic_length"),
    ("svg_selector", "(score&254)>=128", "(score&254)>128", "css_26"),
    ("svg_selector", "(score&254)>=128", "(score&254)>=126", "css_25"),
    ("svg_selector", "c!=95 and ", "", "css_27"),
    ("svg_selector", "c!=95 and ", "", "css_28"),
    ("svg_read_attr", "and (seen&4)==0:", "and true:", "size_33"),
    ("svg_read_attr", "and (seen&4)==0:", "and true:", "size_34"),
    ("svg_head", 'b"<svg:svg"', 'b"<svg:x"', "vector_8"),
    ("svg_head", "s[p]==47", "s[p]==48", "vector_7"),
    ("svg_sniff", "n=4096", "n=4097", "vector_11"),
    ("svg_sniff", "as_u32(base_validate(s.take(n)))!=n", "false", "vector_53"),
    ("svg_bom", "i+=3", "i+=2", "vector_47"),
    ("svg_step", "s[p]!=60", "true", "xml_progress"),
    ("svg_scan", "as_u32(base_validate(s))!=s.len", "false", "xml_invalid"),
    ("svg_initial", "x>=216", "x>216", "xml_53"),
    ("svg_initial", "x>=248", "x>248", "xml_53"),
    ("svg_initial", "x>=8304", "x>8304", "xml_54"),
    ("svg_initial", "12271) or", "12271) and", "xml_55"),
    ("svg_initial", "65533): return true", "65533): return false", "xml_55"),
    ("svg_close", "return 16", "return 15", "xml_0"),
    ("svg_text", "cost>q.left", "cost>=q.left", "budget"),
    ("svg_initial", "x<=983039", "x<983039", "xml_38"),
    ("svg_entity", "return 38", "return 39", "xml_5"),
    ("svg_step", "return 24", "return 23", "xml_2"),
    ("svg_scan", "q.line+=1", "q.line+=2", "xml_1"),
    ("svg_start", "return 13", "return 10", "xml_6"),
    ("svg_start", "return 5", "return 6", "xml_8"),
    ("svg_start", "return 11", "return 10", "xml_14"),
    ("svg_pixels", "factor=inch/mm", "factor=inch/cm", "size_11"),
    ("svg_size", "h=w/(x/y)", "h=w*(x/y)", "size_2"),
    ("svg_view_box", "f<=0.0", "f<0.0", "size_8"),
    ("svg_read_attr", "f>0.0", "f>=0.0", "size_22"),
    ("svg_selector", "score+=256", "score+=258", "css_0"),
    ("svg_candidates", "if tags!=0", "if tags==0", "work_2"),
    ("svg_visit", "progress.left-=cost", "progress.left-=0", "css_0"),
    ("svg_winners", "picks[as_u32(found)]=i", "picks[as_u32(found)]=0", "css_0"),
    ("svg_match", "left-=cost", "left-=0", "css_0"),
    ("svg_decls", "j-=10", "j-=9", "css_0"),
    ("svg_applied", "left-=lengths[i]", "left-=0", "css_0"),
    ("svg_weight", "parent<550", "parent<=550", "value_6"),
    ("svg_present", "italic", "plain", "value_30"),
    ("svg_present", "bits)/100.0", "bits)/10.0", "value_31"),
    ("svg_families", "k<192", "k<3", "font_1"),
    ("svg_escape", "x=x*16+c", "x=x*10+c", "font_16"),
    ("svg_node", "return 22", "return 7", b"<svg><svg/></svg>"),
    ("svg_tree", "node=23", "node=14", b"<svg><switch><path requiredFeatures"),
    ("svg_tree", "condition&1", "condition&0", b"<svg><switch><path requiredFeatures"),
    ("svg_tree", "t.text=1", "t.text=0", b"<svg><text>A<![CDATA["),
    ("svg_put", "op: 0,value: 0", "op: 1,value: n", "merge"),
    ("svg_islands", "node>=14", "node>=21", "island_order"),
    ("svg_rename", "return 143", "return 144", "row_requests"),
    ("svg_attribute", "return 10", "return 9", "row_requests"),
    ("svg_patch_reply", "return 2", "return 3", "row_requests"),
    ("svg_font_id", "state[1]+8", "state[1]+9", "font_index"),
    ("svg_fixed", "bits[1]=33", "bits[1]=34", "patch_state"),
    ("svg_inherit", "return 400", "return 100", "patch_state"),
    ("svg_relative", "bolder", "bold", "patch_state"),
    ("svg_display", "line ", "Line ", "patch_state"),
    ("svg_publish", "weights[id]=value", "weights[id]=parent", "patch_state"),
    ("svg_patch_reply", "state[4]=1", "state[4]=0", "patch_state"),
    ("svg_start", "\n\treturn 7", "\n\treturn 5", "xml_11"),
    ("svg_sheet", "s.len>m[6]", "s.len>=m[6]", "sheet_retry"),
    ("svg_sheet", "count>=m[7]", "count>m[7]", "sheet_retry"),
    ("svg_sheet", "depth>m[9]", "depth>m[9]+1", "sheet_retry"),
    ("svg_decls", "n/4>=limit", "n/4>limit", "sheet_retry"),
    ("svg_warn", "count<256", "count<=256", "row_requests"),
]

# The Rust error text, often with source spans, distinguishes the
# numeric XML refusal paths. Cover the remaining malformed inputs.
for function, status, vector in [
    ("svg_decode", 3, 16), ("svg_decode", 4, 17), ("svg_start", 6, 40),
    ("svg_start", 8, 12), ("svg_start", 9, 7),
    ("svg_start", 10, 13), ("svg_start", 12, 15), ("svg_start", 13, 6),
    ("svg_close", 14, 21), ("svg_close", 15, 22), ("svg_text", 17, 28),
    ("svg_text", 19, 10), ("svg_step", 20, 26), ("svg_step", 21, 27),
    ("svg_step", 22, 24), ("svg_step", 23, 25), ("svg_step", 25, 23),
]:
    seeds.append((function, f"return {status}", "return 5", f"xml_{vector}"))

def mutants(code, cases, edits=seeds):
    # Copy the path from the refusing test to the edit. The original
    # bodies remain reachable from every other test in this batch.
    text = code + cases
    pattern = r"(?m)^(?:@export_abi\n)?(?:pub )?fn (\w+)\(.*(?:\n(?:\t.*|[ ]{2}.*))*"
    bodies = {m[1]:m[0] for m in re.finditer(pattern,text)}
    calls = {k:set(re.findall(r"\b(\w+)\(",v)) & bodies.keys() - {k}
             for k,v in bodies.items()}
    failed = []
    copies = []
    for i,(target,old,new,case) in enumerate(edits):
        if isinstance(case, bytes):
            prefix = ''.join(f'\\x{x:02x}' for x in case)
            root = next(k for k in bodies if k.startswith("test_svg_tree_") and prefix in bodies[k])
        else:
            root = "test_svg_"+case
        names = {target}
        while True:
            parents = {k for k,v in calls.items() if names & v}
            if parents <= names:
                break
            names.update(parents)
        assert root in names, (target,root)
        selected = {root}
        while True:
            children = {c for k in selected for c in calls[k] if c in names}
            if children <= selected:
                break
            selected.update(children)
        rename = {k:f"svg_seed_{i}_{k}" for k in selected}
        rename[root]=f"test_seed_{i}"
        failed.append(rename[root])
        for k,body in bodies.items():
            if k not in selected:
                continue
            if k==target:
                assert old in body,(target,old)
                body=body.replace(old,new,1)
            copies.append(re.sub(r"\b(\w+)(?=\()",lambda m: rename.get(m[1],m[1]),body))
    helpers = re.sub(pattern,lambda m: "" if m[1].startswith("test_") else m[0],cases)
    return code+helpers+"\n"+"\n\n".join(copies)+"\n",failed
