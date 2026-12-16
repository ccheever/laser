"""Faults in the value returned to Rust after a successful K call."""
import csv
import os
from pathlib import Path
import re
import subprocess

# These have a dedicated differential against an independent stock job.
private={
    "la_txn_mark":"3","la_txn_window":"u64::MAX","la_txn_close_marks":"false",
    "la_txn_held":"false","la_txn_hold_root":"0",
    "la_txn_ancestors":"0",
    "la_txn_journal_take":"false",
    "la_txn_stack":"u32::MAX","la_txn_install_calc":"3","la_txn_pop_calc":"u32::MAX",
    "la_txn_journal_push":"false","la_txn_finish_fields":"false",
    "la_txn_bind_removed":"false","la_txn_discard_removed":"false",
    "la_txn_move_children":"false","la_txn_child_span":"u64::MAX",
    "la_txn_review_view":"0","la_txn_deliver":"0",
    "la_txn_unmark":"0","la_txn_move_links":"4",
    "la_txn_post_patch":"0",
    "la_txn_dirty_mark":"false",
    "la_txn_save_chain":"false",
    "la_txn_chain_batch":"0x100000000",
    "la_txn_chain_debit":"0",
    "la_txn_find_root":"1",
    "la_txn_skip_new":"!out_ret",
    "la_txn_changed":"!out_ret",
    "la_txn_calc_px":"out_ret ^ (1u64<<62)",
    "la_txn_find_calc":"u32::MAX",
    "la_txn_review_begin":"0",
    "la_txn_review_answer":"0",
    "la_txn_review_node":"0",
    "la_txn_patch_request":"255",
    "la_txn_changed_range":"!out_ret",
    "la_txn_suspend":"3",
    "la_txn_restore_epoch":"!out_ret",
    "la_txn_end_enter":"0",
    "la_txn_close_request":"0",
    "la_txn_replace":"0",
}

# One entry can have several callers. Mutate the two root decisions
# independently of one another and of observation replacement.
sites={
    "root_select":("restore_root",0,"0"),
    "root_release":("restore_root",1,"out_ret ^ 4"),
    "observation_select":("restore_observation",0,"0"),
    "observation_release":("restore_observation",1,"out_ret ^ 4"),
}

# Exercise membership, first-match order, and a miss on the solve path.
root_trials=("la_txn_find_root","root_admission","root_missing")

def inject_sites(source,rollback,review):
    marker="pub fn la_txn_replace("
    assert source.count(marker)==1
    source=source.replace(marker,"#[track_caller]\n"+marker)
    guards={}
    for label,(method,index,expr) in sites.items():
        start=rollback.index("fn "+method+"(")
        body=rollback[start:rollback.index("fn ",start+3)]
        calls=list(re.finditer(r"txn_k::la_txn_replace\(",body))
        assert len(calls)==2,(method,len(calls))
        line=rollback.count("\n",0,start+calls[index].start())+1
        guards[label]=(f"std::panic::Location::caller().line()=={line}",expr)
    marker="pub fn la_txn_find_root("
    assert source.count(marker)==1
    source=source.replace(marker,"#[track_caller]\n"+marker)
    calls=[i for i,line in enumerate(review.splitlines(),1) if "Self::txn_root(" in line]
    admission,solve=calls
    for label,line in zip(root_trials,(solve,admission,solve)):
        # The two identical keys carry distinct solvers in the stock job.
        condition=f"std::panic::Location::caller().line()=={line} && keys.len()==2 && out_ret==0 && keys[0]==keys[1]"
        guards[label]=(condition,"1" if label==root_trials[0] else "base+keys.len() as u64")
    return source,guards

# Other entries use the stock-checked Cargo tests, examples or the
# private fixture. Keep refusal and malformed-command probes separate
# from the in-domain changes below. Both sets must be detected.
other={
    "la_tree_can_recycle":"false","la_tree_page_insert":"false","la_tree_overflow":"0",
    "la_tree_page_take":"false","la_tree_page_next":"false",
    "la_tree_page_live":"false","la_tree_slot_page":"0",
    "la_tree_prepare_fields":"false","la_tree_unlink_field":"0",
    "la_tree_leaf_save":"0","la_tree_leaf_pop":"0","la_txn_reinstate":"false",
    "la_accepted_change":"4","la_accepted_read":"4","la_counter_change":"4","la_table_read":"0",
    "la_lengths_parse":"255","la_lengths_probe":"255","la_tree_project_admission":"255",
    "la_txn_ask_immediate":"!out_ret","la_txn_candidate":"!out_ret",
    "la_txn_capture":"0","la_txn_chunk":"0","la_txn_chunk_length":"out_ret ^ 1",
    "la_txn_end_poll":"11","la_txn_end_reply":"0","la_txn_escalate":"255",
    "la_txn_evict_program":"255","la_txn_factory":"0","la_txn_finish_frame":"0",
    "la_txn_fixed_frame":"false","la_txn_frame_handoff":"8","la_txn_inserted":"!out_ret",
    "la_txn_leaf_effect":"0","la_txn_move_effects":"0","la_txn_next_frame":"5",
    "la_txn_order_parent":"255","la_txn_pop":"!out_ret","la_txn_product_metrics":"0",
    "la_txn_product_program":"255","la_txn_publication":"255","la_txn_queue":"false",
    "la_txn_receipt_reserve":"u64::MAX","la_txn_release_record":"7","la_txn_removal":"4",
    "la_txn_review_drop":"255","la_txn_review_poll":"10","la_txn_review_status":"1",
    "la_txn_run_request":"255","la_txn_seed_lookup":"false","la_txn_style_targets":"7",
    "la_txn_touch_effect":"0","la_txn_turn_needed":"!out_ret","la_txn_undo_program":"255",
    "la_txn_walk_charge":"!out_ret","la_txn_wide":"!out_ret","la_txn_wide_credit":"true",
    "la_txn_work_counts":"false","la_txn_work_event":"6",
}
for entry in ("leaf_effect","touch_effect","walk_charge","wide","wide_credit"):
    name="la_txn_"+entry
    private[name]=other.pop(name)
changes={**private,**other}

# Use another command the dispatcher understands. In particular DROP
# in place of PRINT completes successfully with the wrong stdout, and
# the no-leaf program bypasses the seeded example's extra output.
alternatives={
    "la_txn_window":("op==2 && withheld!=0","u64::from(remaining)"),
    "la_txn_review_view":("out_ret&8!=0","out_ret ^ 8"),
    "la_txn_deliver":("kind==1","2"),
    "la_txn_unmark":("overlay","1"),
    "la_txn_post_patch":("present","1"),
    "la_txn_run_request":("out_ret==4","5"),
    "la_txn_product_program":("product==1","0x060103"),
    "la_txn_publication":("true","if root { if single {0x04030201} else {0x040201} } else { 0x0807 }"),
    "la_txn_undo_program":("true","9"),
    "la_txn_evict_program":("patched","0x07060504"),
    "la_txn_escalate":("true","0"),
    "la_txn_order_parent":("true","2"),
    "la_txn_review_poll":("true","9"),
    "la_txn_end_poll":("true","3"),
    "la_txn_frame_handoff":("true","5"),
    "la_txn_next_frame":("true","1"),
    "la_txn_removal":("out_ret==2","3"),
    "la_txn_work_event":("out_ret==0","6"),
    "la_txn_suspend":("true","2"),
    "la_txn_patch_request":("out_ret==3","2"),
    "la_lengths_parse":("true","1"),
    "la_lengths_probe":("true","1"),
    "la_tree_project_admission":("true","1"),
    "la_txn_find_calc":("true","0"),
    "la_txn_review_begin":("true","4"),
    "la_txn_review_answer":("true","3"),
    "la_txn_close_request":("out_ret==4 && { static SENT: std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false); !SENT.swap(true,std::sync::atomic::Ordering::Relaxed) }","5"),
    "la_txn_review_drop":("kind==1","3"),
    "la_txn_finish_frame":("true","1"),
    "la_txn_receipt_reserve":("true","0"),
    "la_txn_replace":("true","out_ret ^ 3"),
}
# The success bit alone does not carry the result of a slice write.
writes={
    "la_txn_reinstate":"place[1] ^= 1",
    "la_txn_journal_push":"journal[0].epoch ^= 1",
    "la_txn_bind_removed":"journal[0].parent_epoch ^= 1",
    "la_txn_move_children":"if !children.is_empty() { m[27+56*children[0] as u32 as usize] ^= 1; }",
    "la_txn_finish_fields":"if !commit { m[27+56*index as usize] ^= 1; }",
    "la_txn_dirty_mark":"bounds[1] ^= 1",
    "la_txn_save_chain":"if !saved.is_empty() { saved[0] ^= 1; }",
    "la_txn_fixed_frame":"fields[3] ^= 64",
    "la_txn_seed_lookup":"extra[0] ^= 1",
    "la_txn_restore_epoch":"value[0] ^= 1",
    "la_txn_changed_range":"range[0] ^= 1",
    "la_txn_work_counts":"totals[0] = totals[0].wrapping_add(1)",
}
valid={"valid_"+name:name for name in alternatives.keys() | writes.keys()}

def hooks(name,guards):
    trials={name:("commit" if name=="la_txn_end_enter" else "true",changes[name])}
    if name=="la_txn_replace": trials.update({k:guards[k] for k in sites})
    if name=="la_txn_find_root": trials={k:guards[k] for k in root_trials}
    if name=="la_txn_end_enter": trials["rollback_enter"]=("!commit","u32::MAX")
    if name in alternatives:
        condition,expr=alternatives[name]
        trials["valid_"+name]=(f"({condition}) && out_ret!=({expr})",expr)
    write=""
    if name in writes:
        write=f"""
    if std::env::var("TXN_CHANGE").as_deref()==Ok("valid_{name}") && out_ret {{
        {writes[name]};
        eprintln!("changed valid_{name}");
    }}
"""
    # In the negative controls the consumer gets the original value
    # back after the fault. A check against it must not earn a witness.
    # At the audited finder, independently recompute the Rust position.
    original="out_ret"
    if name=="la_txn_find_root":
        original="""base+keys.iter().position(|&key| key==((u64::from(index)<<32)|u64::from(generation)))
            .unwrap_or(keys.len()) as u64"""
    return write+"".join(f"""
    if std::env::var("TXN_CHANGE").as_deref()==Ok("{label}") && {condition} {{
        eprintln!("changed {label}");
        let prior={original};
        out_ret={expr};
        if let Ok(mode)=std::env::var("TXN_BYPASS") {{
            if prior!=out_ret {{
                eprintln!("bypassed {label}");
                if mode=="compare" {{assert_eq!(out_ret,prior);}}
            }}
            return Ok(prior);
        }}
    }}
""" for label,(condition,expr) in trials.items())

def samples_for(directory):
    # Keep the original test invocation as well as its private test filter.
    return sorted(directory.iterdir(),key=lambda p:(p.suffix!=".private",p.name))

def consumers():
    # Pin the failing *operation*, not a line number or the exit code.
    # An assertion added before that operation cannot serve as evidence.
    result={}
    with Path(__file__).with_name("consumers.tsv").open() as f:
        for row in csv.DictReader(f,delimiter="\t"):
            for label in row["substitutions"].split():
                assert label not in result
                result[label]=(row["file"],row["consumer"])
    return result

def downstream(work,expected,trial,intact):
    if not expected: return None
    path,operation=expected
    def panics(run):
        text=(run.stdout+run.stderr).decode(errors="replace")
        return re.findall(r"panicked at (.*?):(\d+):(\d+):\n(.*)",text)
    # Exclude the caught overflow deliberately exercised by the fixture.
    normal=set(panics(intact))
    for site in panics(trial):
        if site in normal: continue
        file,line,column,message=site
        if path.startswith("library/"):
            if file.endswith("/"+path) and message==operation: return operation
            continue
        if file!=path: continue
        source=(work/path).read_text()
        if path.endswith("/rollback.rs"):
            source+=Path(__file__).with_name("extra.rs").read_text()
        lines=source.splitlines()
        if int(line)<=len(lines) and lines[int(line)-1][int(column)-1:].startswith(operation):
            return path+" "+operation
    return None

def probe(trace):
    env=dict(os.environ)
    env.pop("TXN_TRACE",None)
    env.pop("TXN_BYPASS",None)
    observed=Path(__file__).with_name("extra.txt").read_bytes().splitlines()
    extra=next(p for p in (trace/"la_txn_skip_new").iterdir()
               if "txn_runtime_observations" in p.read_text())
    work=trace.parents[1]/"layout-api/txn_styles"
    expected=consumers()

    def invoke(sample,change,mode=None):
        exe,cwd,*args=sample.read_text().splitlines()
        settings=dict(env,TXN_CHANGE=change)
        if mode: settings["TXN_BYPASS"]=mode
        return subprocess.run([exe,*args],env=settings,cwd=cwd,capture_output=True,timeout=90)
    def rows(trial):
        return [r for r in trial.stdout.splitlines() if r.startswith(b"TXN ")]
    def witness(name,sample,trial,intact):
        if ("changed "+name).encode() not in trial.stderr+trial.stdout: return None
        if name=="valid_la_txn_publication":
            if trial.returncode or sample.read_bytes()!=extra.read_bytes(): return None
            if b"TXN named 0 1 0 Some(Block)" not in rows(trial): return None
            if not any(r.startswith(b"TXN inside ") and r not in observed for r in rows(trial)): return None
            return "changed root receipt and isolated patch"
        if name in root_trials:
            if trial.returncode or sample.read_bytes()!=extra.read_bytes(): return None
            # A later match changes the solver. Missing the root at either
            # site suppresses its only receipt. Every run must finish.
            want=b"TXN named 0 "+(b"1 1 Some(Flex)" if name==root_trials[0] else b"0 0 None")
            if want in rows(trial) and want not in observed: return want.decode()
            return None
        if trial.returncode:
            return downstream(work,expected.get(name),trial,intact)
        if sample.read_text()==extra.read_text() and rows(trial)!=observed:
            return "changed private observations"
        if "/examples/" in sample.read_text().splitlines()[0] and trial.stdout!=intact.stdout:
            return "changed example output"
        return None
    baseline=invoke(extra,"")
    assert baseline.returncode==0 and rows(baseline)==observed
    results={}
    bypasses={}
    baselines={extra.read_bytes():baseline}
    for name in [*private,*root_trials[1:],*sites,"rollback_enter",*other,*sorted(valid)]:
        entry=valid.get(name,name)
        samples=[extra] if entry not in other else samples_for(trace/entry)
        for sample in samples:
            key=sample.read_bytes()
            if key not in baselines: baselines[key]=invoke(sample,"")
            intact=baselines[key]
            assert intact.returncode==0,(name,sample)
            outcome=witness(name,sample,invoke(sample,name),intact)
            if entry in ("la_txn_run_request","la_txn_product_program","la_txn_seed_lookup","la_txn_fixed_frame") and name in valid:
                if outcome!="changed example output": continue
            if not outcome: continue
            if name in changes or name in root_trials:
                for mode in ("return","compare"):
                    bypass=invoke(sample,name,mode)
                    marked=("bypassed "+name).encode() in bypass.stdout+bypass.stderr
                    assert (mode=="return")== (bypass.returncode==0),(name,mode,bypass.returncode)
                    assert not witness(name,sample,bypass,intact),(name,mode,"accepted bypass")
                    # libtest captures stderr of passing tests.
                    if mode=="compare": assert marked,(name,"unreached bypass")
                bypasses[name]=["return","compare"]
            results[name]=outcome
            break
        if name not in results: print("no successful-result witness",name,flush=True)
    missing=changes.keys() | sites.keys() | valid.keys() | {"rollback_enter",*root_trials}
    missing-=results.keys()
    assert not missing,("discarded successful K answer",sorted(missing))
    assert bypasses.keys()==changes.keys()|set(root_trials)
    print("refused",len(results),"successful result substitutions and",len(bypasses),"bypass pairs",flush=True)
    return results,bypasses
