"""Compile each fault in its own copy of the path from an existing test."""
import re
import subprocess

def skip_present(offset):
    prefix=f"let p={offset}\n\t\tlet _=la_scene_put(edit w:, edit dst:, v: data[p], n: 1)\n\t\tif "
    return prefix+"data[p]!=0", prefix+"false"


# Name of positive test, K function, unique replacement.
SEEDS=[
    ("odd_chunk","scene_advance","idx%32==0","idx%64==0"),
    ("walk_range","fresh_walk","if start>edges.len or n>(edges.len-start)/3","if false"),
    ("exact_write","scene_put","if w.pos>as_u64(dst.len)","if w.pos>=as_u64(dst.len)"),
    ("plan_suffix","interim_next","as_u64(index)<state[10]","at+5<plan.len"),
    ("reuse_key","interim_reuse","0..<candidate.len","1..<candidate.len"),
    ("unwind_prefix","apply_receipt","state[3]=as_u64(live)","state[3]=as_u64(count)"),
    ("reloan","scene_poll","s[24]=la_graph_bit(j.direct)","s[24]=0"),
    ("reloan","scene_job","if s.len>=25","if s.len>25"),
    ("skip_end","receipt_diff_job_step","if i%32==0 and edges[pa+2]!=0 and edges[pa+2]==edges[pb+2]", "if false"),
    ("root_0","constraint_space_root","a.tag==LA_AVAILABLE_DEFINITE","a.tag!=LA_AVAILABLE_DEFINITE"),
    (198,"interim_job_new","live!=node","live==node"),
    (198,"interim_job_new","expected[i]!=space[i]","false"),
    (198,"interim_job_step","units: 1","units: 0"),
    (198,"interim_plan","plan[at+3]=la_graph_xy(x:, y:)","plan[at+3]=la_graph_xy(x: y, y: x)"),
    (198,"interim_job_drop","releases[1]=state[3]","releases[1]=0"),
    ("cancel","interim_job_cancel","state[2]=0","state[2]=1"),
    ("cancel","interim_reuse","if (candidate[24]&1)!=0","if false"),
    ("cancel","scene_delta","return LU_MIN","return LU_MAX"),
    ("cancel","interim_job_job_deliver_shaping","return false","return true"),
    (227,"scene_intern","if la_scene_content_equal","if false and la_scene_content_equal"),
    (108,"scene_finish_fragment","mapped[child]-1","mapped[child]"),
    (108,"scene_finish_fragment","data[space+35]=as_u64(token)","data[space+35]=as_u64(token)+1"),
    (108,"scene_finish_fragment","data[f+21]=as_u64(ex)|4294967296","data[f+21]=as_u64(ex)"),
    (108,"scene_finish_fragment","data[f+5]=as_u64(lines)|4294967296","data[f+5]=as_u64(lines)"),
    (46,"scene_space_bytes","if i==14 or i==16","if i==14"),
    (108,"canonical_tree_to_bytes","w.pos-length-8","w.pos-length"),
    (108,"scene_fragment_bytes","flags>>32","flags>>31"),
    (201,"scene_line","selection<<2","selection<<1"),
    (202,"scene_line","flags=flags|2","flags=flags|1"),
    (226,"scene_line","v: data[p+k], n: 4","v: data[p+k]^1, n: 4"),
    (109,"layout_receipt_to_bytes","v: as_u64(root)","v: as_u64(root)+1"),
    (110,"scene_compare","tag: LA_SCENE_REORDER","tag: LA_SCENE_REMOVE"),
    (110,"scene_compare","tag: LA_SCENE_UPDATE","tag: LA_SCENE_REMOVE"),
    (110,"scene_compare","tag: LA_SCENE_REMOVE","tag: LA_SCENE_INSERT"),
    (113,"scene_compare","tag: LA_SCENE_REPLACE","tag: LA_SCENE_REMOVE"),
    (229,"scene_emit","j.tail==128","j.tail==129"),
    (115,"receipt_diff_job_step","first..<256","first..<257"),
    ("apply","apply_receipt","state[0]!=state[1]","false"),
    ("apply","scene_edit","(pass==0)","(pass==1)"),
    ("apply","scene_edit","records[at+6]=ops[src+6]","records[at+6]=0"),
    ("walk","fresh_walk","a: px, b: la_graph_x(xy), subtract: false","a: px, b: la_graph_x(xy), subtract: true"),
    ("patches","layout_job_published_child","if index!=0","if index==0"),
    ("patches","scene_advance","j.consumed=j.consumed+1","j.consumed=j.consumed"),
    ("patches","receipt_diff_job_kept","j.finished=true","j.finished=false"),
    ("capacity","scene_retire","s[20]=reply[3]","s[20]=0"),
    ("capacity","receipt_diff_job_drop","s[17]=as_u64(j.depth)","s[17]=0"),
    ("capacity","scene_put","if w.pos>as_u64(dst.len)","if w.pos>0"),
    ("collision","scene_content_equal","if data[x+1]!=data[y+1]","if false"),
    ("collision","scene_content_equal","if data[x+2+i]!=data[y+2+i]: return false","if data[x+2+i]!=data[y+2+i]: return true"),
    ("collision","scene_intern","if la_scene_content_equal(data:, x: as_u32(table[start+id]), y: at)","if true"),
    ("tree_loans","canonicalize_fragment_tree","n>stack.len","n>=stack.len"),
    ("tree_loans","canonicalize_fragment_tree","n>mapped.len","n>=mapped.len"),
    ("tree_loans","canonicalize_fragment_tree","n>buckets.len/20","n>=buckets.len/20"),
    ("tree_loans","canonicalize_fragment_tree","n>(table.len-6)/10","n>=(table.len-6)/10"),
    ("tree_loans","canonicalize_fragment_tree","if depth>=n: return false","if depth>=n: return true"),
    ("tree_loans","canonicalize_fragment_tree","if data[f+26+idx*2]>=as_u64(n): return false","if data[f+26+idx*2]>=as_u64(n): return true"),
    ("tree_loans","canonicalize_fragment_tree","if mapped[child]==0","if true"),
    ("interim_loans","scene_root","words.len<37","words.len<=37"),
    ("interim_loans","scene_root","if words.len<37: return false","if words.len<37: return true"),
    ("interim_loans","interim_plan","parent.id>=i","parent.id>i"),
    ("interim_loans","interim_plan","if map.len>0","if false"),
    ("interim_loans","interim_reuse","candidate.len<26 or","candidate.len<26 and"),
    ("compact","apply_receipt","if records[i*LA_SCENE_ROW]==LA_SCENE_REMOVE","if false"),
    ("compact","apply_receipt","start+n>records.len","start+n>=records.len"),
    ("compact","apply_receipt","start+n>map.len","start+n>=map.len"),
    ("priority","scene_emit","if not j.direct and","if not j.direct or"),
    ("priority","scene_pop","heap[child+1]>heap[child]","heap[child+1]<heap[child]"),
    ("refusal","receipt_diff_job_step","if j.finished or j.refused","if j.finished and j.refused"),
    (109,"layout_receipt_to_bytes","if present!=0","if true"),
    (96,"scene_flow_bytes","if data[p+4]!=0","if data[p+4]==0"),
    (96,"scene_flow_bytes","if data[p+8]!=0","if data[p+8]==0"),
    (234,"scene_space_bytes","if data[p]==0","if false"),
    (234,"scene_space_bytes","if width==3","if false"),
    (234,"scene_space_bytes",*skip_present("at+4+i*3")),
    (234,"scene_space_bytes",*skip_present("at+10+i*2")),
    # Third audit, X5, and the same fault at the removed-key edit.
    ("unwind_insert","scene_edit","if tag!=LA_SCENE_INSERT: return as_u64(count)|4294967296","if tag!=LA_SCENE_INSERT: return as_u64(start)|4294967296"),
    ("unwind_insert","scene_edit","if records[at]==LA_SCENE_REMOVE: return as_u64(count)|4294967296","if records[at]==LA_SCENE_REMOVE: return as_u64(start)|4294967296"),
    # Operations passed out in parts, and the page reserve.
    ("drain","scene_poll","j.flushed=j.flushed+as_u32(s[22])","j.flushed=j.flushed"),
    ("drain","scene_emit","let at=j.count-j.flushed","let at=j.count"),
    ("drain","receipt_diff_job_keep","j.flushed=count","j.flushed=0"),
    ("request_sizes","scene_reserve","top+1024>as_u64(pool)","top+1023>as_u64(pool)"),
    ("request_sizes","scene_window","return 34359738368|window","return 30064771072|window"),
    ("slot_reuse","scene_take","j.free=p/4+1","j.free=0"),
    ("slot_reuse","scene_unmatched","if j.free!=0: j.free=as_u32(pending[p])","if j.free!=0: j.free=0"),
]


def mutants(source):
    functions={m[1]:m[0] for m in re.finditer(r"^(?:pub )?fn (\w+)\(.*\n(?:\t.*\n|\n)*",source,re.M)}
    calls={name:set(re.findall(r"\b(la_\w+)\(",body))-{name} for name,body in functions.items()}
    for i,(test,fn,before,after) in enumerate(SEEDS):
        target="la_"+fn
        entry="test_la_scene_"+(f"trace_{test}" if isinstance(test,int) else test)
        assert functions[target].count(before)==1,(target,before)
        names={target}
        for name in functions:
            if calls[name]&names:names.add(name)
        assert entry in names, entry
        path={entry}
        for name in reversed(functions):
            if name in path:path.update(calls[name]&names)
        assert target in path
        rename={n:f"la_scene_seed_{i}_{n}" for n in path}
        rename[entry]=f"test_la_seed_{i}"
        for n in functions:
            if n not in path:continue
            body=functions[n]
            if n==target:body=body.replace(before,after)
            yield re.sub(r"\b(\w+)(?=\()",lambda m:rename.get(m[0],m[0]),body)


def check(laser,out,prod,source):
    test=out/"mutated.lsrk"
    helpers=source[source.index("fn la_scene_load("):source.index("pub fn test_la_scene_cancel(")]
    helpers+=source[source.index("fn la_scene_bounded_tree("):source.index("pub fn test_la_scene_tree_loans(")]
    helpers+=re.search(r"^fn la_scene_elastic_trace\(.*\n(?:\t.*\n|\n)*",source,re.M)[0]
    test.write_text(prod+"\n"+helpers+"\n"+"\n".join(mutants(source)))
    proc=subprocess.run([laser,"test",test],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (out/"mutations.log").write_text(proc.stdout)
    killed={int(i) for i in re.findall(r'FAIL test_la_seed_(\d+): pilot=Ok\(0\) arm1=`test_la_seed_\d+ 0 0` arm2=`test_la_seed_\d+ 0 0`',proc.stdout)}
    if len(killed)!=len(SEEDS):
        print(proc.stdout[-2500:])
        raise RuntimeError(f"unconfirmed mutations {set(range(len(SEEDS)))-killed}")
    print("mutations refused",len(killed))
    return dict(rejected=len(killed),seeds=SEEDS)
