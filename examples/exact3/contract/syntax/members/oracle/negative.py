"""Clone only the path from a vector to a seeded fault, then require rejection."""
from pathlib import Path
import gzip,re

source=Path("cases.lsrk").read_text()
vectors=[s.split("\t") for s in gzip.decompress(Path(__file__).with_name("vectors.tsv.gz").read_bytes()).decode().splitlines()]
starts=list(re.finditer(r'^(?:pub )?fn (\w+)\(',source,re.M))
functions={}
for m in starts:
    rest=source[m.start():]
    end=re.search(r'\n(?=\S)',rest)
    functions[m[1]]=rest[:end.end() if end else None].rstrip()+"\n"
def choose(op, *args):
    if op in ('row','view','is_method'):return 'test_cs_mem_'+op+'_0'
    for i,a in enumerate(vectors):
        if a[:1+len(args)]==[op,*args]:
            return f"test_cs_mem_{op}_{i}"
    raise ValueError((op,args))

cases=[]
def fault(fn, before, after, test):
    target="cs_"+fn
    assert functions[target].count(before)==1,(target,before)
    copies={}
    def path(name):
        if name in copies: return copies[name]
        body=functions[name]
        if name==target:
            body=body.replace(before,after)
        else:
            # Limit the graph to calls back into this group.
            for child in set(re.findall(r'\b(cs_\w+)\(',body)) & set(functions):
                if child!=name and child in group:
                    new=path(child)
                    if new: body=body.replace(child+'(',new+'(')
            if body==functions[name]:return None
        alias=f"cs_mem_fault_{len(cases)}_{name}"
        # A test entry keeps its original assertion. Its caller demands false.
        clones.append(body.replace("pub fn ","fn ").replace(name+'(',alias+'('))
        copies[name]=alias
        return alias
    clones=[]
    entry=path(test)
    assert entry,(target,test)
    cases.append(''.join(clones)+f'pub fn test_cs_mem_refuse_{len(cases)}() -> bool:\n  return not {entry}()\n')

group=set(functions)-set(re.findall(r'^(?:pub )?fn (\w+)\(',Path("syntax.lsrk").read_text(),re.M))
fault("consequence_word","tag:,","tag: 1,",choose("consequence","0"))
fault("tool_derive",'b"tool:"','b"tool!"',choose("tool"))
fault("is_method","!=CS_NONE","==CS_NONE",choose("is_method"))
fault("method_form","count>1","count>2",choose("form","","2"))
fault("argument","index=i+%1","index=i+%2",choose("arg","","0"))
fault("method_fix",'b"replace"','b"replAce"',choose("method_fix","replace".encode().hex()))
fault("mem_one_edit","or a.len!=b.len","or a.len==b.len",choose("method_fix","trimz".encode().hex()))
fault("refusal",'b"findIndex"','b"findIndeX"',choose("refusal","findIndex".encode().hex()))
fault("step_kind","tag:,","tag: 1,",choose("kind","0"))
fault("failure_named","CS_FETCH_NAMES","CS_CALL_NAMES",choose("named","FetchFailure","decode".encode().hex()))
fault("failure_word","CS_CALL_NAMES","CS_FETCH_NAMES",choose("word","CallFailure","0"))
fault("failure_line",'b" times "','b" time "',choose("line","10","","0","true"))
fault("mem_escape","code==10","code==11",choose("line","11",'a\\"\t\n𐀀'.encode().hex()))
fault("anatomy_is_empty"," and "," or ",choose("empty","0","9"))
fault("anatomy_written","src: CS_PART","src: CS_SECTION",choose("written"))
fault("anatomy_declared",'b": "','b":!"',choose("declared"))
fault("take_marks","1-(slot>>31)","slot>>31",choose("view"))
fault("take_marks","keep[i]=0","keep[i]=1",choose("view"))
fault("splice_after","at[i]=hi-lo","at[i]=hi",choose("after"))
fault("members_declared","group==8","group==7",choose("names"))
fault("splice","dst[pos]=block[i]","dst[pos]=0",choose("splice"))
fault("param_text","0x8000000000000000","0x8000000000000001",choose("number",str(1<<63)))
fault("param_text","src: text",'src: b""',choose("string","☘\0é".encode().hex()))
for name in ["param_attr","sequence_option"]:
    fault(name,"name:,","name: text,",choose("lookup","6161","616162626161cebb6100"))
fault("member_put","rows[at+1]=variant","rows[at+1]=0",choose("row"))
fault("member_put","cells[start+i]=fields[i]","cells[start+i]=0",choose("row"))
fault("mem_valid",'b"ooo/rr/rff/rrob/"','b"ooo/rr/rf/rrob/"',choose("row"))
fault("mem_valid",'b"////r/w/fo/ff/ro/"','b"r////r/w/fo/ff/ro/"',choose("row"))
fault("mem_shape","v>65535","v>65536","test_cs_mem_payload_refusal")
fault("member_put","cursor[1]=end","cursor[1]=start","test_cs_mem_payload_retry")
fault("mem_find","pairs.len%3!=0 or","pairs.len%3!=0 and","test_cs_mem_lookup_boundaries")
fault("mem_find","pairs.len%3","pairs.len%2","test_cs_mem_lookup_boundaries")
fault("mem_partition","nodes[at+2]<child or nodes[at+4]<attr","false","test_cs_mem_marks_boundaries")
fault("take_marks","past>nodes","past>=nodes","test_cs_mem_marks_exact_stack")
fault("failure_line","kind>=3","kind>3","test_cs_mem_step_preflight")
fault("failure_fragment","c.size==0","c.size!=0",choose("line","11",'a\\"\t\n𐀀'.encode().hex()))
fault("member_constant","id==7","true","test_cs_mem_payload_constant_bounds")
fault("argument","index=i+%1","index=as_u64(as_u32(i))+%1",choose("arg","foo".encode().hex(),str(1<<32)))
fault("take_marks","stack[i]=roots-1-i","stack[i]=i","test_cs_mem_marks_two_roots")
fault("members_declared","group<9","group<10","test_cs_mem_names_tasks_only")
fault("splice_after","if hi<lo: return false\n    at[i]=hi-lo","at[i]=hi-%lo","test_cs_mem_after_first_interval")
fault("param_text","0x8000000000000000","0x8000000000000001","test_cs_mem_number_negative_zero_neighbour")
fault("take_marks","nodes[base]==1","nodes[base]==2","test_cs_mem_marks_slot_then_sibling")
fault("failure_line"," or (kind!=CS_NONE and kind>=4)","","test_cs_mem_step_fetch_last_kind")
fault("failure_line","kind>=3","kind>3","test_cs_mem_step_call_last_kind")
fault("failure_fragment","at>dst.len","at>=dst.len","test_cs_mem_step_fragment")
fault("argument_overflows","checked and","true and","test_cs_mem_idiom_profile")
fault("mem_window","4294967294/stride","4294967293/stride","test_cs_mem_payload_window")
fault("splice","ends[g]=pos","ends[g]=0","test_cs_mem_splice_prefix_on_error")
fault("failure_fragment","c.size==0","false","test_cs_mem_step_fragment")
Path("negative.lsrk").write_text(Path("joined.lsrk").read_text()+Path(__file__).with_name('replay.lsrk').read_text()+Path(__file__).parents[1].joinpath('tests.lsrk').read_text()+''.join(cases))
print(len(cases),"targeted faults")
