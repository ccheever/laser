"""Exercise session failure paths in a small join for quick fault checks."""
from pathlib import Path
import re
from laser_tests import laser_test
from run import OUT, build, run

def fixtures():
    return "\n".join(Path(f"oracle/{name}.lsrk").read_text() for name in ("boundary","journal","publication","shaping","cold"))


def private_names():
    source=fixtures()
    names=re.findall(r"^fn (test_la_session_\w+)\(",source,re.M)
    required="""
        mismatch cancel install cancel_during_diff empty_refusal projection style
        intrinsic intrinsic_escalate commit_snapshot rollback_snapshot
        batch_capacity install_mixed compact_journal work_identity work_bookmark
        work_no_keep work_child work_refusal overlay_swap overlay_limits wide_range index_retry
        cold_drain cold_serial cold_retry reserved_batch invalid_batch tree_restore tree_discard
        tree_undo_edits tree_keep_edits commit_root multiple_roots
        rollback_root cancel_root shape_reply shape_queue shape_epoch shape_retirement shape_late
        """.split()
    assert len(set(names))==len(names)==source.count("fn test_")
    assert set("test_la_session_"+name for name in required)<=set(names)
    return names


SEEDS=[
    ("cold serial wrap", "serial=la_obs_next(serial)", "serial=serial+%1"),
    ("cold pass serial", "serial=c.pass_serial\n\t\t\tc.last_serial=0", "serial=0\n\t\t\tc.last_serial=0"),
    ("cold job generation", "job.generation!=d.generation", "job.generation==d.generation"),
    ("cold cache room", "(p-4)/5>=rows.len/LA_GRAPH_WORDS", "(p-4)/5>rows.len/LA_GRAPH_WORDS"),
    ("cold cache advance", "d.after=1", "d.after=2"),
    ("cold question order", "la_session_cold_poll(d:, job:, c:, staged:)!=action", "false"),
    ("cold observation save", "prior.journal=la_txn_should_save", "prior.journal=false and la_txn_should_save"),
    ("cold graph edge", "a[p+1]!=0xffffffffffffffff", "a[p+1]!=0xfffffffffffffffe"),
    ("cold space hold", "edit breaks:, space: as_u32(op))", "edit breaks:, space: 0xffffffff)"),
    ("cold record advance", "d.index=d.index+1", "d.index=d.index"),
    ("cold mark transfer", "d.moved=d.moved+1", "d.moved=d.moved"),
    ("cold clear marks", "c.bookmarks=0\n\t\td.done=true", "c.bookmarks=1\n\t\td.done=true"),
    ("cold measured leaf", "if leaf and c.leaves!=0xffffffff", "if not leaf and c.leaves!=0xffffffff"),
    ("shape pending leak","bindings[take.id-1]=0","bindings[take.id-1]=id"),
    ("shape ticket reuse","ticket.run_index<s.next","ticket.run_index>s.next"),
    ("shape stale delivery","if take.present: return 2","if true: return 2"),
    ("shape deferred order","if s.last==0: s.first=id","if true: s.first=id"),
    ("shape cluster across chunks","id: words[start*5-1]","id: 0"),
    ("shape early finish","if rows[p+10]==0 or not la_job_ticket_same","if false or not la_job_ticket_same"),
    ("shape provisional","frame.provisional=LaOptionalRevision(present: true, value: job.serial)","frame.provisional=LaOptionalRevision(present: false, value: 0)"),
    ("shape live at finish","let decision=la_job_shape_finish(live:, success: rows[p+10]==1)","let decision=la_job_shape_finish(live: true, success: rows[p+10]==1)"),
    ("shape target frame","if frame.handle!=as_u32(rows[p+6]>>32) or index","if false or index"),
    ("shape retire twice","if rows[p+1]==0: return 1","if false: return 1"),
    ("shape recycled run","rows[p+7]=0\n\tbindings[slot-1]=id","bindings[slot-1]=id"),
    ("shape answer offset","let at=span.start+index\n\t\tif answers","let at=index\n\t\tif answers"),
    ("lost root lease","if not la_fragment_arena_release(edit slots:, edit fifo:, id: q.fresh): return false","if false: return false"),
    ("published stale root","root.solver!=w.old.solver","false"),
    ("root snapshot edges","if not save_legacy and old.present:","if false:"),
    ("missing observation save","if la_txn_should_save(t:, log:, tag: LA_TXN_OBS, key: root.node): return false","if false: return false"),
    ("root queue undo","let _=la_session_undo_space(edit spaces:, edit exclusions:, edit breaks:, id: w.key.space)","let _=true"),
    ("missing legacy hold","edit ops: ops.as_mut_slice(), action: 2, id: as_u64(q.fresh)","edit ops: ops.as_mut_slice(), action: 2, id: as_u64(q.old)"),
    ("root run serial","event[17]=q.serial","event[17]=0"),
    ("legacy on multi","if w.single: legacy=held","if true: legacy=held"),
    ("discard saved solver","root.solver=as_u32(log[at+5]>>32)","root.solver=0"),
    ("root receipt","edit receipts:, receipt:, emitted: true, consumed: true","edit receipts:, receipt: 0, emitted: true, consumed: true"),
    ("six questions","if n>6 or index>=n or answers.len/2<n","if n>=6 or index>=n or answers.len/2<n"),
    ("release capacity","if q.answered>q.questions or answers.len/2<q.questions","if false"),
    ("absent rectangle","if o.has_static_rect:\n\t\tlet r=o.static_rect","if true:\n\t\tlet r=o.static_rect"),
    ("absent container","if o.has_containing_block:\n\t\tlet c=o.containing_block","if true:\n\t\tlet c=o.containing_block"),
    ("projection rows","if slots.len<4 or rows.len/LA_GRAPH_WORDS<slots[3]: return 0","if false: return 0"),
    ("edit parent generation","la_tree_pack(a.node)!=la_tree_pack(parent.node)","false"),
    ("edit reservations","t.undo>=owners.len or owners[t.undo]!=0 or la_ancestor_undo_pending","t.undo>=owners.len or la_ancestor_undo_pending"),
    ("edit returned node","a.node=result.node","a.node=a.node"),
    ("edit owner sequence","a.entry=entry","a.entry=0"),
    ("edit token depth","a.depth=LA_SESSION_NO_LEAF_SLOT","a.depth=0"),
    ("edit transfer","if status==0: log[at]=0","if status!=0: log[at]=0"),
    ("edit direction","(t.ending and t.end.commit!=commit): return LA_SESSION_TREE_BAD\n\tlet at=a.entry*16\n\tlet tag=log[at]","false: return LA_SESSION_TREE_BAD\n\tlet at=a.entry*16\n\tlet tag=log[at]"),
    ("edit detached walk","if not complete or la_ancestor_undo_pending(walk)","if la_ancestor_undo_pending(walk)"),
    ("edit commit","if action==LA_TXN_DISCARD:\n\t\tlog[at]=0","if action==LA_TXN_DISCARD:\n\t\tlog[at]=1"),
    ("edit second step","complete: log[at]==0","complete: false"),
    ("tree session","job.session!=a.session or job.generation!=a.generation: return false","job.generation!=a.generation: return false"),
    ("tree generation","job.session!=a.session or job.generation!=a.generation: return false","job.session!=a.session: return false"),
    ("tree handle","job.serial!=a.job or job.tree!=a.tree","job.serial!=a.job"),
    ("tree identity","or m[4]!=a.identity or","or false or"),
    ("tree payload","or owners[a.entry]!=a.payload","or false"),
    ("tree sequence","owners[entry]=sequence","owners[entry]=as_u64(as_u32(sequence))"),
    ("tree hold","op: LA_LEAF_SAVE, index: k.index","op: LA_LEAF_REMOVE, index: k.index"),
    ("tree token retirement","owners[a.entry]=0","owners[a.entry]=a.payload"),
    ("tree leaf twice","for i in 0..<3: result[i]=0\n\telse:","for i in 0..<3: result[i]=result[i]\n\telse:"),
    ("tree discard","let _=la_txn_discard(edit h:, log:, at:)","let _=true"),
    ("tree walk","if more: cursor.records=0","if more: cursor.records=1"),
    ("batch header","as_u32(fifo[0])>=fifo.len: return false\n\tif ops.len<3 or ops[2]>","as_u32(fifo[0])>=fifo.len: return true\n\tif ops.len<3 or ops[2]>"),
    ("absent fragment","if p==0: return false\n\t\t\tlet holds=la_session_count","if false: return false\n\t\t\tlet holds=la_session_count"),
    ("root installation","q.root or q.action!=LA_TXN_INSTALL or q.answered!=q.questions: return false\n\tvar draft: FixedArray[u64, 74]","(q.root and q.action!=LA_TXN_INSTALL) or q.answered!=q.questions: return false\n\tvar draft: FixedArray[u64, 74]"),
    ("unfinished installation","q.root or q.action!=LA_TXN_INSTALL or q.answered!=q.questions: return false\n\tvar draft: FixedArray[u64, 74]","q.root or (q.action!=LA_TXN_INSTALL and q.answered!=q.questions): return false\n\tvar draft: FixedArray[u64, 74]"),
    ("overlay key extent","return keys[2]<=as_u64(keys.len)","return keys[2]<as_u64(keys.len)"),
    ("overlay data extent","used>data.len/6: return LA_OBS_NONE","used>=data.len/6: return LA_OBS_NONE"),
    ("overlay end","values.len>0xffffffff-start","values.len>=0xffffffff-start"),
    ("overlay key check","return keys[2]<=as_u64(keys.len)","return true"),
    ("overlay data check","used>data.len/6: return LA_OBS_NONE","false: return LA_OBS_NONE"),
    ("overlay moved leaf","key: moved, value: as_u64(index)+1","key: moved, value: as_u64(index)+2"),
    ("overlay moving stale row","if index!=last and la_obs_find(t: keys, key: moved)!=as_u64(used):","if false:"),
    ("overlay dirty width","data[at]=range[0]","data[at]=as_u64(as_u32(range[0]))"),
    ("overlay upper width","data[at+1]=range[1]","data[at+1]=as_u64(as_u32(range[1]))"),
    ("overlay child width","edit t: values, key: child, value: 1","edit t: values, key: as_u64(as_u32(child)), value: 1"),
    ("overlay first insert","if la_obs_put(edit t: keys, key:, value: as_u64(used)+1)!=1:","if la_obs_put(edit t: keys, key:, value: as_u64(used)+1)==1:"),
    ("implicit keep","if keep:\n\t\t\teffects.bookmark","if layout:\n\t\t\teffects.bookmark"),
    ("foreign overlay","if n!=0 and start!=mark.overlays.start","if false"),
    ("overlay size","data[index*6+5]=as_u64(start)|(count<<32)","data[index*6+5]=as_u64(start)|(as_u64(n)<<32)"),
    ("overlay swap","if index!=used: data[index*6+i]=data[used*6+i]","if false: data[index*6+i]=data[used*6+i]"),
    ("retired owner","if retired.overlays.count!=0: return false","if false: return false"),
    ("work session","a.session!=b.session or a.generation!=b.generation","a.generation!=b.generation"),
    ("work generation","a.generation!=b.generation or a.job!=b.job","a.job!=b.job"),
    ("work sequence","sequence=sequence+1\n\tt.sequence=sequence","sequence=sequence\n\tt.sequence=sequence"),
    ("work node","t.node==la_tree_pack(frame.node)","true"),
    ("saved credit","if immediate or action==LA_TXN_ENTER_FRAME: t.credit=0","if immediate: t.credit=0"),
    ("default frame cost","if t.action==LA_TXN_STEP_FRAME and cost==0: cost=1","if false: cost=1"),
    ("bookmark reservation","if old==0 and used>=data.len/6","if used>=data.len/6"),
    ("overlay transfer","retired=la_session_bookmark(data:, index: i)","retired=la_session_new_mark(fragment:, serial:)"),
    ("terminal consumption","run.action=0\n\trun.answer=0","run.action=run.action\n\trun.answer=0"),
    ("memo refusal","if w.effects.memo.dirty: memo=w.effects.memo","if false: memo=w.effects.memo"),
    ("parent revision","provisional: effects.revision","provisional: top.provisional"),
    ("child cost","spent:, children:, leaves:, refusal:)","spent:, children: 0, leaves:, refusal:)"),
    ("replace epoch","draft[at+2]=answers[n+i]","draft[at+2]=row[at+2]"),
    ("standing prefix","draft[11]=row[11]","draft[11]=0"),
    ("accepted serial","draft[4]=q.serial","draft[4]=0"),
    ("accepted hold","edit ops:, action: 2, id: as_u64(q.fresh)","edit ops:, action: 2, id: as_u64(q.old)"),
    ("accept stale space","if answers[n+i]!=(LA_OBS_SOME|row[at+2])","if false"),
    ("accept saturated hold","if count==0xffffffff: return false","if false: return false"),
    ("undo space","if edges.token.present:\n\t\tlet _=la_break_interner_release","if false:\n\t\tlet _=la_break_interner_release"),
    ("restore unused log","for i in 0..<5: log[at+i]=prior[i]","for i in 0..<5: log[at+i]=log[at+i]"),
    ("restore unused snapshot","saved[start+i]=old[i]","saved[start+i]=saved[start+i]"),
    ("restore absent row","present=live\n\tlog[at+4]=0","present=true\n\tlog[at+4]=0"),
    ("restore used cursor","used=count\n\tt.undo=next.undo","used=used\n\tt.undo=next.undo"),
    ("snapshot index","used=count\n\treturn 1","used=0\n\treturn 1"),
    ("save capacity","used==saved.len/LA_OBS_WORDS or slots.len<4","used<=saved.len/LA_OBS_WORDS or slots.len<4"),
    ("repeated release","if count==1: queued=1\n\t\t\t\telse: count=count-1","if count==1: queued=1\n\t\t\t\telse: count=count"),
    ("queued fragment","if count==1: queued=1","if count==1: queued=0"),
    ("retain after queue","if count==1: queued=1","if count==1: count=count-1"),
    ("wide batch","ops[2]>as_u64(ops.len-3)","as_u32(ops[2])>ops.len-3"),
    ("cold replay header","if ops[0]==2:\n\t\tif not la_txn_save_header","if false:\n\t\tif not la_txn_save_header"),
    ("cold old header","epoch: row[2], run: row[3]","epoch: draft[2], run: draft[3]"),
    ("last release","if count==1: needed=needed+1","if count==1: needed=needed"),
    ("restore snapshot","present=live\n\tlog[at+4]=0","present=false\n\tlog[at+4]=0"),
    ("consume saved row","saved[start+i]=0","saved[start+i]=1"),
    ("wrong generation","log[at+1]!=la_tree_pack(key)","false"),
    ("intrinsic epoch","answers[n+i]=epoch","answers[n+i]=as_u64(as_u32(epoch))"),
    ("intrinsic size","x: sizes.min_content, y: sizes.max_content","x: sizes.min_content, y: sizes.min_content"),
    ("intrinsic release","if (answers[i]>>32)==2:","if (answers[i]>>32)==3:"),
    ("intrinsic order","edit answers:, n:, prefix: i)","edit answers:, n:, prefix: 0)"),
    ("retain rollback","let _=la_exclusion_space_interner_release(edit a: exclusions, id: ex.id)","let _=la_exclusion_space_interner_release(edit a: exclusions, id: ex.id+1)"),
    ("missing space","retained=0x100000000|as_u64(space)","retained=0"),
    ("wrong prefix","let j=prefix-1-i","let j=i"),
    ("discard mismatch","let equal=la_parent_summary_eq(style:, a: before, b: after)","let equal=true"),
    ("refuse exact FIFO","if not la_graph_room(fifo:, count: needed): return false","if not la_graph_room(fifo:, count: needed+1): return false"),
    ("drop last hold","if slots[p+3]==1: needed=1","if slots[p+3]==1: needed=0"),
    ("duplicate install","answers[n+i]=0\n\tq.answered=0\n\tq.action=0","answers[n+i]=0\n\tq.answered=0\n\tq.action=LA_TXN_INSTALL"),
    ("absent payload","dst[21]=la_session_present(f.exclusions_out)","dst[21]=la_graph_optional(f.exclusions_out)"),
    ("exact capacity","if words>as_u64(dst.len)","if words>=as_u64(dst.len)"),
    ("vertical position","flows[at+2]=la_session_raw(o.static_position.y)","flows[at+2]=la_session_raw(o.static_position.x)"),
    ("writing mode","dst[3]=as_u64(style.writing.mode)","dst[3]=as_u64(style.writing.direction)"),
    ("cancel twice","q.action!=LA_TXN_INSTALL: return false","q.action!=LA_TXN_RELEASE: return false"),
]


def focused(joined=None, extra=""):
    # Keep the transitive definitions of the tests, in production order.
    if joined is None:
        joined=(OUT/"combined.lsrk").read_text()
    full=joined+"\n"+fixtures()+"\n"+extra
    pattern=r"^(?:@[^\n]+\n)*(?:pub )?(?:fn|record|sum|slab|const|owner) (\w+)"
    declarations=list(re.finditer(pattern,full,re.M))
    blocks={m[1]:full[m.start():n.start() if n else None]
            for m,n in zip(declarations,declarations[1:]+[None])}
    pending=[name for name in blocks if name.startswith(("test_la_session_","test_la_graph_summary_"))]
    tests=pending.copy()
    keep=set()
    while pending:
        name=pending.pop()
        if name not in keep:
            keep.add(name)
            calls=set(re.findall(r"\b\w+\b",blocks[name]))
            pending.extend((calls & blocks.keys())-keep)
    source="\n".join(s for k,s in blocks.items() if k in keep)
    # Declaration slicing drops imports. Rebuild the header from the
    # surviving uses. K rejects unused names, even on a needed sibling.
    from groups import IMPORT
    from imports import consumer
    used=set(re.findall(r"\b\w+\b",re.sub(r"//[^\n]*","",source)))
    headers=[]
    for file,symbols in IMPORT.findall(joined):
        if file=="exchange.lsrk" or (file=="fields.lsrk" and 'from "exchange.lsrk" import ' not in joined):
            source=consumer(source,(OUT/file).read_text(),module=file)
            continue
        required=[name for name in symbols.split(", ") if name in used]
        if required:
            headers.append(f'from "{file}" import {", ".join(required)}')
    source="\n".join([*headers,source])
    return source,tests


def sweep_inputs(source):
    from groups import IMPORT
    # The focused entry omits unused production declarations. Include exactly
    # the module files still read by the compiler, including nested imports.
    pending = [name for name, _ in IMPORT.findall(source)]
    modules = set()
    while pending:
        path = OUT / pending.pop()
        if path not in modules:
            modules.add(path)
            pending.extend(name for name, _ in IMPORT.findall(path.read_text()))
    return ["oracle/session.py", "oracle/groups.py", "oracle/imports.py",
            "oracle/session.mjs", *sorted(modules)]


def check():
    from sweeps import sweep
    source,tests=focused()
    assert tests==private_names()
    path=OUT/"session_test.lsrk"
    path.write_text(source)
    control=laser_test(path)
    assert control["ok"] and control["passed"]==len(tests) and not control["failed"],control
    print("session control",control["passed"],control["failed"],flush=True)

    def reject_seeds():
        result={}
        for name,old,new in SEEDS:
            assert old and source.count(old)==1,(name,source.count(old))
            path.write_text(source.replace(old,new))
            report=laser_test(path, expect_failure=True)
            assert report["passed"]+report["failed"]==len(tests),(name,report)
            assert set(report["arms"])=={"native-o3","native-asan-ubsan","pilot"}
            assert report["failed"] and report["passed"],(name,report)
            result[name]=report["failed"]
            print("session",name,report["passed"],report["failed"],flush=True)
        return result

    evidence = {}
    result = sweep("session", SEEDS, source, sweep_inputs(source), reject_seeds, evidence)
    # Module builds export only declared host entries. Keep the tests
    # private in production and expose every control in the Wasm harness.
    entry,count=re.subn(r"^fn test_la_session_", "@export_abi\nfn test_la_session_",source,flags=re.M)
    assert count==len(tests)
    path.write_text(entry)
    wasm=OUT/"session_test.wasm"
    build(path,"wasm32",["-o",wasm])
    run("node","oracle/session.mjs",wasm,*tests)
    return {"tests":len(tests),"wasm32":len(tests),"mutations":result, "sweeps":evidence}


if __name__=="__main__":
    print(check())
