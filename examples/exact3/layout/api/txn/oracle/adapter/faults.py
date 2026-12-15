"""Faults in the value returned to Rust after a successful K call."""
import os
from pathlib import Path
import re
import subprocess

# These have a dedicated differential against an independent stock job.
private={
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

def inject_sites(source,rollback):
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
    return source,guards

# Other entries use the stock-checked Cargo tests, examples or the
# private fixture. Prefer an impossible opcode for a command consumer.
other={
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

def hooks(name,guards):
    trials={name:("commit" if name=="la_txn_end_enter" else "true",changes[name])}
    if name=="la_txn_replace": trials.update(guards)
    if name=="la_txn_end_enter": trials["rollback_enter"]=("!commit","u32::MAX")
    return "".join(f"""
    if std::env::var("TXN_CHANGE").as_deref()==Ok("{label}") && {condition} {{
        eprintln!("changed {label}");
        out_ret={expr};
    }}
""" for label,(condition,expr) in trials.items())

def samples_for(directory):
    # Keep the original test invocation as well as its private test filter.
    return sorted(directory.iterdir(),key=lambda p:(p.suffix!=".private",p.name))

def probe(trace):
    env=dict(os.environ)
    env.pop("TXN_TRACE",None)
    observed=Path(__file__).with_name("extra.txt").read_bytes().splitlines()
    extra=next(p for p in (trace/"la_txn_skip_new").iterdir()
               if "txn_runtime_observations" in p.read_text())

    def invoke(sample,change):
        exe,cwd,*args=sample.read_text().splitlines()
        return subprocess.run([exe,*args],env=dict(env,TXN_CHANGE=change),cwd=cwd,
                              capture_output=True,timeout=15)
    def rows(trial):
        return [r for r in trial.stdout.splitlines() if r.startswith(b"TXN ")]
    baseline=invoke(extra,"")
    assert baseline.returncode==0 and rows(baseline)==observed
    results={}
    baselines={extra.read_bytes():baseline}
    for name in [*private,*sites,"rollback_enter",*other]:
        samples=[extra] if name not in other else samples_for(trace/name)
        for sample in samples:
            key=sample.read_bytes()
            if key not in baselines: baselines[key]=invoke(sample,"")
            intact=baselines[key]
            assert intact.returncode==0,(name,sample)
            trial=invoke(sample,name)
            if ("changed "+name).encode() not in trial.stderr+trial.stdout: continue
            outcome=None
            if trial.returncode!=0: outcome="failed invocation"
            elif sample.read_text()==extra.read_text() and rows(trial)!=observed:
                outcome="changed private observations"
            elif "/examples/" in sample.read_text().splitlines()[0] and trial.stdout!=intact.stdout:
                outcome="changed example output"
            if outcome:
                results[name]=outcome
                break
        if name not in results: print("no successful-result witness",name,flush=True)
    missing=changes.keys() | sites.keys() | {"rollback_enter"}
    missing-=results.keys()
    assert not missing,("discarded successful K answer",sorted(missing))
    print("refused",len(results),"successful result substitutions",flush=True)
    return results
