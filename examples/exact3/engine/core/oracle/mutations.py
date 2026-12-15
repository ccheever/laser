"""Each edit must compile and fail the named test on a passing subset."""
import json, os, re, subprocess
from pathlib import Path
from join import k_source

src=Path(__file__).resolve().parent.parent
vectors=Path("vectors.lsrk").read_text().splitlines(keepends=True)
blobs={line.split()[1][9:].lower().rstrip(":"):line for line in vectors if line.startswith("const CORE_VEC_")}
first=vectors.index(blobs['traces_0'])
blobs['traces_0']+=''.join(vectors[first+1:first+4])
results=[]

def check(group, files, inputs, seeds):
    source="".join(k_source(p) for p in ["types",*files])
    source+="".join(blobs[name] for name in inputs)
    path=Path(group+"_seed.lsrk")
    for test, before, after in [("","",""),*seeds]:
        if test:
            assert source.count(before)==1, (before,source.count(before))
        path.write_text(source.replace(before,after,1) if test else source)
        cmd=[os.environ["LASER"],"test",str(path),"--target=native64"]
        r=subprocess.run(cmd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        output=r.stdout
        if not test:
            assert not r.returncode and "3-arm parity" in output, output[:800]
            continue
        assert r.returncode and f"FAIL test_core_{test}:" in output and "3-arm parity" in output, (before,output[:1200])
        assert "FuelExhausted" not in output
        results.append(dict(group=group,before=before,after=after,refused_by="test_core_"+test))
        print(group,repr(before),"rejected",flush=True)
    path.unlink()

check("window",["lead/window2d","lead/window_storage","lead/window2d_tests","oracle/window_trace","oracle/native","oracle/window_replay"],["bounds","traces_0","exhaustion"],[
    ("bounds_vectors","r0>r1","r0==r1"),
    ("bounds_vectors","sticky_rows>total_rows","sticky_rows<total_rows"),
    ("traces_0","next.next_id+=1","next.next_id+=2"),
    ("traces_0","next.version+=1","next.version+=2"),
    ("traces_0","live.at(k)","live.at(k)+1"),
    ("traces_0","\t\tw.entered=0","\t\tw.entered=1"),
    ("window_overlap_capacity","let arrivals=count-kept","let arrivals=count"),
    ("window_overlap_capacity","let departures=as_u64(previous)-kept","let departures=as_u64(previous)"),
    ("window_counters","if core_view_sparse(w): removed=live.at(2*k+1)","if false: removed=live.at(2*k+1)"),
    ("window_capacity_limit","count>4294967295: return CORE_RESOURCE_EXHAUSTED","count>=4294967295: return CORE_RESOURCE_EXHAUSTED"),
    ("window_sparse_word_limit","if n>2147483647: return CORE_ALLOCATION_REFUSED","if n>=2147483647: return CORE_ALLOCATION_REFUSED"),
    ("window_capacity_limit","need>4294967295", "need>=4294967295"),
    ("window_capacity_limit","count>18446744073709551615-next_id", "count>=18446744073709551615-next_id"),
    ("window_sparse_reserve","if not core_window_reserve(edit words: stage, count: required):","if false:"),
    ("window_copy_departures","let words=2*(w.entered+w.left)","let words=2*w.entered"),
    ("window_delta_edges","if index>=state.left: return 0","if index>=state.left: return 1"),
    ("window_copy_limits","if words>capacity:","if words>=capacity:"),
    ("window_independent_storage","saved[i]=stage.at(w.count+i)","saved[i]=0"),
    ("window_independent_storage","cells[i]=live.at(i)","cells[i]=0"),
    ("window_refusal_and_retry","if w.version==18446744073709551615","if w.version==1"),
    ("window_counters","w.count=used/2","w.count=0"),
    ("window_counters","w.next_id=next_id","w.next_id=1"),
    ("window_counters","next.left=0\n\t\tw=next","next.left=0\n\t\tnext.r0=w.r0\n\t\tw=next"),
])
check("column",["lead/column","oracle/column_replay"],["columns","pages"],[
    ("page_rows","slot=(page+1)*CORE_PAGE_SIZE","slot=(page+2)*CORE_PAGE_SIZE"),
    ("page_rows","if directory.at(page+1)!=CORE_NO_SLOT: return slot","if directory.at(page+1)==CORE_NO_SLOT: return slot"),
    ("column_vectors","old.generation!=id.generation","old.generation==id.generation"),
    ("column_vectors","cell.generation==id.generation","cell.generation!=id.generation"),
    ("column_vectors","cells[i]=core_paged_column_default()","cells[i]=cells.at(i)"),
    ("column_directory_edges","if p>=directory.len: return CORE_NO_SLOT","if p>directory.len: return CORE_NO_SLOT"),
    ("column_budget","cells.len>base:","cells.len>base+1:"),
    ("discarded_page_reuse","directory[0]=base","directory[0]=CORE_NO_SLOT"),
])
check("slots",["lead/slot","oracle/slot_replay","lead/slot_tests"],["slots","slot_images"],[
    ("slot_vectors","waiting.epoch<=state.acknowledged","waiting.epoch>state.acknowledged"),
    ("slot_vectors","h.first==CORE_NO_SLOT: h.last=CORE_NO_SLOT","h.first==CORE_NO_SLOT: h.last=h.last"),
    ("slot_vectors","m.generation+=1","m.generation+=2"),
    ("slot_vectors","cell.released_mount=mount+1","cell.released_mount=mount"),
    ("slot_vectors","h.issued+=1","h.issued+=2"),
    ("slot_vectors","state.heads=item.heads","state.heads=state.heads"),
    ("nested_rewind","a.watermark==b.watermark","a.watermark==a.watermark"),
    ("slot_undo_steps","while undo.len>mark and completed<limit:\n\t\tundo.pop()", "while undo.len>mark and completed<=limit:\n\t\tundo.pop()"),
    ("slot_undo_steps","while undo.len>mark and completed<limit:\n\t\tlet item", "while undo.len>mark and completed<=limit:\n\t\tlet item"),
    ("slot_release_budget","if status==0: state.heads=h","if true: state.heads=h"),
    ("slot_budget","if not undo.push(page): return CORE_ALLOCATION_REFUSED","if not undo.push(page): return CORE_OUT_OF_BOUNDS"),
    ("slot_invalid_heads","if slot!=base: return CORE_OUT_OF_BOUNDS","if slot!=base: return CORE_STALE_SLOT"),
    ("permanent_retirement","epoch>state.acknowledged","epoch!=state.acknowledged"),
    ("slot_limits","h.issued>=4294967295-CORE_SLOT_LIMIT","h.issued>=4294967295-CORE_SLOT_LIMIT+1"),
    ("slot_limits","slot>=CORE_SLOT_LIMIT: return core_slots_failed(CORE_ALLOCATION_REFUSED)","slot>=CORE_SLOT_LIMIT: return core_slots_failed(CORE_STALE_SLOT)"),
])
check("table",["lead/table_work","oracle/table_replay"],["debug","release"],[
    ("table_vectors","work.counts=next","work.counts=core_table_zero()"),
    ("table_vectors","return debug","return true"),
    ("table_vectors","bytes_copied: 0","bytes_copied: 1"),
])
check("action",["vendor/base/text","lead/action_bits","lead/action","oracle/action_replay"],["held","action"],[
    ("held_vectors",">0x7ff0000000000000",">=0x7ff0000000000000"),
    ("action_vectors","if argument: return CoreActionKind.ArgumentType","if argument: return CoreActionKind.SlotType"),
    ("action_vectors","CoreValueError.NonFinite: return CoreActionKind.NonFiniteValue","CoreValueError.NonFinite: return CoreActionKind.StringTooLong"),
    ("action_vectors","names.push(bytes[i])","names.push(0)"),
    ("action_budgets","while names.len>start:","while names.len>start+1:"),
    ("action_tags","CoreActionKind.RouterRefused: return 13","CoreActionKind.RouterRefused: return 12"),
    ("action_rejected_names","base_validate(name)!=as_u64(name.len)","false"),
])
Path("mutations.json").write_text(json.dumps(results,indent=2))
