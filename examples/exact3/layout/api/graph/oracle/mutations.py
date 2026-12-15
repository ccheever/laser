"""Compile each changed K body. Only an observed test failure kills a seed."""
import json
import re
import subprocess
from pathlib import Path

SEEDS = [
    ("M5 exact queue capacity","count: need-1","count: need","drain_exact"),
    ("M6 second basis"," or data[at+4]!=la_graph_option(key.percent_basis.second)","","basis"),
    ("M7 column content"," or rows[la_graph_offset(content)]!=la_graph_node(node)","","columns"),
    ("M10 finished epoch"," or f.key.epoch!=key.epoch","","cache_epoch"),
    ("column separator","hi: 2, lo: column","hi: 1, lo: column","column_order"),
    ("terminal poll","if piece!=0: return 0","if piece==0: return 0","column_order"),
    ("column offset","cursor[1]=piece+1","cursor[1]=piece","column_order"),
    ("chunk continuation","index+1==count","index+1!=count","chunk"),
    ("cursor before edges","tag: LA_GRAPH_CHUNK, id: following.id","tag: LA_GRAPH_SPACE, id: following.id","chunk"),
    ("missing memo", "nat_baseline: LA_NO_LEAF_UNIT", "nat_baseline: 0", "memo"),
    ("vertical clipping","if mode!=LA_WRITING_MODE_HORIZONTAL_TB:", "if mode==LA_WRITING_MODE_HORIZONTAL_TB:", "overflow"),
    ("horizontal extent","result.width=size.width", "result.width=size.height","overflow"),
    ("vertical extent","result.height=size.height", "result.height=size.width","overflow"),
    ("basis dependency","deps.calc.first==0) or ignores", "true) or ignores","normalize"),
    ("block dependence","and deps.available_block==0:",":","normalize"),
    ("preferred size","or solver==LA_SOLVER_GRID or","or false or","normalize"),
    ("bounds","style.auto_min and style.auto_max","style.auto_min or style.auto_max","normalize"),
    ("generation rollover","if flags[p+1]!=generation: bits=0","if false: bits=0","flag"),
    ("false flag","bits=(bits&(~(known<<1)))|known","bits=bits|known","flag"),
    ("layout victim","return kind*12+9","return kind*12+6","cache"),
    ("provisional","if f.provisional.present: return true","if false: return true","cache"),
    ("proof","hi: f.proof, lo: id","hi: 2, lo: id","cache"),
    ("solver key","hi: solver+1, lo: key.space","hi: 1, lo: key.space","cache"),
    ("cache drop","epoch: 0, all: true","epoch: 0, all: false","cache"),
    ("indefinite capacity","at=51","at=42","sizes"),
    ("definite capacity","at=123","at=114","sizes"),
    ("intrinsic promotion","start:, end: at, width: 9","start:, end: start, width: 9","sizes"),
    ("reacquisition","if slots[p+3]>1:\n\t\tslots[p+3]=slots[p+3]-1\n\t\tslots[p+4]", "if false:\n\t\tslots[p+3]=slots[p+3]-1\n\t\tslots[p+4]", "3"),
    ("hold saturation","p==0 or slots[p+3]==LA_GRAPH_NONE","p==0 or slots[p+3]==0","saturation"),
    ("rollback","slots[p+3]=slots[p+3]-1\n\t\t\treturn false", "slots[p+3]=slots[p+3]\n\t\t\treturn false","capacity"),
    ("stale ticket","slots[p+4]=1","slots[p+4]=0","capacity"),
    ("duplicate edge","slots[c+4]=slots[c+4]+1","slots[c+4]=1","capacity"),
    ("outgoing line","tag: LA_GRAPH_LINES, id: lines.id","tag: LA_GRAPH_LINES, id: token.id","capacity"),
    ("refusal","if not reserved or not la_graph_can_insert","if not la_graph_can_insert","capacity"),
    ("eager threshold","if length<=8:", "if length<8:", "reentrant"),
    ("callback identity","or la_graph_front(fifo)!=request", "or false", "reentrant"),
    ("edge order","tag: LA_GRAPH_EXCLUSION, id: exclusions.id","tag: LA_GRAPH_EXCLUSION, id: token.id","reentrant"),
    ("scroll floor", "value.raw<0: return LaOptionalUnit(present: true, raw: 0)", "value.raw<0: return value", "child"),
    ("scroll ceiling", "value.raw>height: return LaOptionalUnit(present: true, raw: height)", "value.raw>height: return value", "child"),
    ("previous generation","rows[at]!=la_graph_node(node) or", "false or", "child"),
    ("reuse epoch","prev.epoch==epoch","true","child"),
    ("space transfer","if not transferred: n+=1","if transferred: n+=1","holds"),
    ("token multiplicity","lo: explicit_token.id","lo: space","holds"),
    ("foreign poll","lookup.begun and lookup.session!=arena.session","false","producer"),
    ("pending lookup","or not reply.id.present: return none","or false: return none","producer"),
    ("foreign lines","arena.session==reply.session and reply.id.present","true and reply.id.present","producer"),
    ("cache reservation","if not la_graph_room(fifo:, count: need): return false\n\tif evict:", "if false: return false\n\tif evict:", "atomic"),
    ("eviction cutoff","data[at+1]<epoch):\n\t\t\tlet _=la_fragment_arena_release","false):\n\t\t\tlet _=la_fragment_arena_release","atomic"),
    ("column identity","la_graph_node(value.node)!=la_graph_node(node)","false","columns"),
    ("column retirement","tag: LA_GRAPH_ITEMS, id: cursor","tag: LA_GRAPH_LINES, id: cursor","columns"),
    ("callback retry","if more and not la_graph_enqueue","if false and not la_graph_enqueue","resume"),
    ("zero credit","if remaining==0: return 0","if remaining==0: return 1","resume"),
    ("observation transfer","cache.observed=LaOptionalId(present: false","cache.observed=LaOptionalId(present: true","cache_page"),
    ("normalized origin","session: arena.session, value: normalized","session: arena.session, value: value","normalization"),
]

def narrow(code,group):
    # Minimize only the compiled dependency closure. Keep each called
    # function verbatim and use the exact same test as in the full replay.
    from mutant import closure
    todo=re.findall(r"(?m)^pub fn (test_la_graph_"+group+r"(?:_[0-9]+)?)\(",code)
    assert todo,group
    return closure(code,todo)

def mutate(laser,code,out):
    killed=[]
    for i,(name,old,new,group) in enumerate(SEEDS):
        small=narrow(code,group)
        assert small.count(old)==1,(name,small.count(old))
        src=out/f"mutant_{i}.lsrk"
        src.write_text(small.replace(old,new))
        p=subprocess.run([laser,"test",src,"--json"],capture_output=True,text=True)
        if not p.stdout.startswith("{"):
            raise RuntimeError((name,p.stdout[-400:],p.stderr[-400:]))
        result=json.loads(p.stdout)
        if not result.get("failed"):
            raise AssertionError((name,result))
        killed.append(name)
        print("rejected",name,result["failed"])
    return killed
