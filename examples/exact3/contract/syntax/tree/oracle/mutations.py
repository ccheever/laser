"""Run each fault against actual replay functions, trimming unrelated K code."""
from pathlib import Path
import os, re, subprocess
source = Path("checks.lsrk").read_text()
def select(code, tests):
    if tests.startswith("@"):
        keep=tests[1:]
        code="".join(line for line in code.splitlines(keepends=True)
                     if not line.startswith("  if not (") or keep in line or "return false" not in line)
        tests="vector_"
    units = re.split(r"(?=^(?:(?:pub )?fn|record|sum|const) )",code,flags=re.M)
    names = {m[1]: u.replace('@export_abi','') for u in units
             if (m:=re.match(r"(?:pub )?(?:fn|record|sum|const) (\w+)",u))}
    pending = [n for n in names if re.match("test_cs_tree_"+tests,n)]
    keep = set()
    while pending:
        n = pending.pop()
        if n in keep: continue
        keep.add(n)
        pending.extend(set(re.findall(r"\b\w+\b",names[n])) & names.keys() - keep)
    return "".join(unit for key,unit in names.items() if key in keep)
seeds = [
    ("col","keys[at+1]!=span[1]","false","lookup_order"),
    ("end_col","keys[at+2]!=span[2]","false","lookup_order"),
    ("nested_list","list>=ranges.len/2","list>ranges.len/2","nested_action_limits"),
    ("merge_empty","ends[i]<start or ends[i]>keys.len","ends[i]<=start or ends[i]>keys.len","merge_edges"),
    ("wide_rebase","payload[i]>4294967295: return false","payload[i]>4294967295: return true","merge_edges"),
    ("right_half","if cmp<0:","if false:","lookup_order"),
    ("published","id<d.rows and id<rows.len/4","id<=d.rows and id<rows.len/4","publication_bounds"),
    ("range_start","r.start>r.end or r.end>d.edges","r.start>r.end and r.end>d.edges","publication_bounds"),
    ("range_end","r.end>d.edges or r.end>edges.len","r.end>d.edges and r.end>edges.len","publication_bounds"),
    ("source_isolation","keys[at+3]==span[3]","keys[at+3]>=span[3]","source_isolation"),
    ("wide_index","kind==6 or kind==8","kind==6","wide_index"),
    ("malformed_control","attrs.len%3!=0","false","invalid_control_rows"),
    ("short_output","if n>=order.len: return CS_NONE","if n>=order.len: return 0","metadata_limits"),
    ("app_count","left>1 or right>1","left>1 and right>1","metadata_limits"),
    ("empty_key","mid<start or end<mid","mid<=start or end<mid","empty_key"),
    ("mark","if site.len<5 or cs_expr_expression_id","if site.len<5 and cs_expr_expression_id","span"),
    ("wide_cell","if value>4294967295: return CS_NONE","if value>4294967295: return 0","descriptor_limits"),
    ("range_count","if id>=t.ranges or id>=kinds.len","if id>t.ranges or id>=kinds.len","range_capacity"),
    ("u16","if kind==1: return id<=65535","if kind==1: return id<65535","scalar_limits"),
    ("byte","if kind==3: return id<=255","if kind==3: return id<255","scalar_limits"),
    ("transfer_header","program.len%3!=0 or lengths.len<5","program.len%3!=0 and lengths.len<5","transfer_limits"),
    ("arm_order","if body>=arm: return CS_NONE","if body>arm: return CS_NONE","earlier_arm"),
    ("visitor","if shape.start==CS_NONE: return CS_NONE","if shape.start!=CS_NONE: return CS_NONE","word_visitor"),
    ("edges","if v>=4294967295: return false","if v>4294967295: return false","rebase_lists"),
    ("effects","if tag==10 and call==CS_NONE","if tag==10","@cs_tree_test_ast"),
    ("send","if tag==3: dst[n*3+2]=1","if tag==3: dst[n*3+2]=0","@cs_tree_test_ast"),
    ("enum","if tag==0: bits[id]=1","if tag==0: bits[id]=0","@cs_tree_test_ast"),
    ("source","left[j]==right[i]","left[j]!=right[i]","@cs_tree_test_conflict"),
    ("remap","spans[i*5+3]=source_id","spans[i*5+2]=source_id","span"),
    ("occurrence","occurrence<=lengths[i]","occurrence<lengths[i]","span"),
    ("span","site[4]=0","site[4]=1","span"),
    ("authored","if tags[i]==0","if tags[i]!=0","authored"),
    ("local","if alias!=CS_NONE","if alias==CS_NONE","@cs_use_name_local"),
    ("missing","if not found:","if found:","@cs_tree_test_message"),
    ("carrier","if carrier==0","if carrier==1","@cs_tree_test_carrier"),
    ("rebase","value+as_u64(base_ranges)","value+as_u64(base_rows)","rebase"),
    ("publish","d.root=root","d.root=0","publish"),
    ("load","lengths[2]=t.ranges","lengths[2]=0","@cs_tree_test_wire"),
    ("routes","rows[id*4]=kind","rows[id*4]=kind\n  if kind==106: rows[id*4]=105","@cs_tree_test_wire"),
    ("colours","rows[id*4]=kind","rows[id*4]=kind\n  if kind==109: rows[id*4]=108","@cs_tree_test_wire"),
    ("modules","rows[id*4]=kind","rows[id*4]=kind\n  if kind==139: rows[id*4]=140","@cs_tree_test_wire"),
    ("forms","tag==2 and paths!=0","tag==2 and paths==0","@cs_tree_test_forms"),
    ("word","partition account keep-sealed","partition account kept-sealed","@cs_tree_test_word"),
    ("outcome","CS_TREE_OUTCOMES, word: name","CS_TREE_OUTCOMES, word: CS_TREE_OUTCOMES","@cs_outcome_variant_from_name"),
    ("refine","if tag<3: return pos","if tag<4: return pos","@cs_tree_test_target"),
    ("pattern","tag==0: return bindings","tag==1: return bindings","@cs_match_pattern_bindings"),
    ("vnext","if cmp==0: a+=1","if cmp!=0: a+=1","@cs_tree_test_merge"),
    ("first_app","if field==9:","if field==99:","@cs_tree_test_merge"),
    ("collections","id: c, field: 2","id: c, field: 1","meta"),
    ("metadata","id: meta, field: 10","id: meta, field: 8","meta"),
    ("prop","if cmp==0: found=i","if cmp!=0: found=i","keys"),
    ("store", "d.rows=id+1","d.rows=id","store"),
    ("control","case_eq(a: word, b: b\"checkbox","case_eq(a: word, b: b\"CheckX","@cs_tree_test_controls"),
    ("arms","tag==18","tag==19","@cs_tree_test_type"),
    ("text","scratch[a]&scratch[b]","scratch[a]|scratch[b]","@cs_tree_test_type"),
    ("part", "dst[pos]=32", "dst[pos]=33", "failed_attribute"),
    ("state", "attr[0]!=58", "attr[0]==58", "@cs_state_of"),
    ("spelling", "a.len>64", "a.len>=64", "@cs_one_spelling_edit"),
    ("suggest", "found=i", "found=0", "@cs_tree_test_suggestion"),
]
if __name__=="__main__":
    with open('rejected','w') as log:
        for name, old, new, tests in seeds:
            variant=select(source,tests)
            if tests.startswith("@"):tests="vector_"
            assert variant.split("pub fn test_cs_tree_")[0].count(old)==1,old
            f=Path(f"seed_{name}.lsrk")
            f.write_text(variant.replace(old,new,1))
            p=subprocess.run([os.environ['LASER'],'test',str(f)],text=True,capture_output=True)
            out=p.stdout+p.stderr
            f.with_suffix('.log').write_text(out)
            assert p.returncode and re.search("FAIL test_cs_tree_"+tests,out), (name,out[:700])
            print(name, file=log)
            print("rejected", name)
