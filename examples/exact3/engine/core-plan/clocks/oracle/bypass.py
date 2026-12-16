"""Compare the adapter with the original Rust, then skip each entry separately."""
import json
import os
from pathlib import Path
import re
import subprocess
from bounded import run

# The return path skips the complete entry, including every K call.
SKIPS = {
    "timers": dict(virtual_frame="0.", row_interval="0.", beat_after="0.",
                   init="Ok(())", timer_boot_error="String::new()", gate_step="Ok(port::TimerBatch::default())", apply="()",
                   due="None", step="Ok(Vec::new())", reschedule_live="()"),
    "live_time": dict(instant="false", english="None", eq="false", default="Self {epoch_at_zero:0.,utc_offset:0.,locale:String::new(),time_zone:String::new()}",
                      from_host_facts="Self::default()", due="None", has_text="false",
                      stage="Ok((self.clone(), false))")
}


# Each entry has a native return to perturb, and a call to discard in the
# independent control build. The control then runs the actual Rust body.
REPLIES = {
    "timers.virtual_frame": ("cp_clocks_virtual_frame", "out_ret=0.;", "2.,6"),
    "timers.row_interval": ("cp_clocks_interval", "out_ret=0.;", "0,100"),
    "timers.beat_after": ("cp_clocks_beat_after", "out_ret=0.;", "1.,2.,3."),
    "timers.init": ("cp_clocks_batch", "if boot {out_ret=0;}", "1,true,true"),
    "timers.timer_boot_error": ("cp_clocks_boot_wire", "if out_ret>0 && (out_ret as usize)<=dst.len() {dst[0]=88;}", '&[],b"",&mut [0;64]'),
    "timers.gate_step": ("cp_clocks_eval", "out_ret=4;", "8,0,0,0,false"),
    "timers.apply": ("cp_clocks_apply", None, "&[1,0,0,0,0,1,0],&[],&mut [0;7],&mut []"),
    "timers.due": ("cp_clocks_due", "out_ret=u32::MAX;", "&[1,0,0]"),
    "timers.step": ("cp_clocks_finish", "slot[3]=17f64.to_bits();", "0,100,false,true,100.,100.,100.,&[0;7],&[],&[],&mut [0;7]"),
    "timers.reschedule_live": ("cp_reschedule_live", "slot[3]=17f64.to_bits();", "0,100,100.,320.,320.,&mut [1,0,0,0,0,1,0]"),
    "live_time.instant": ("cp_clocks_instant", "out_ret=false;", "0."),
    "live_time.english": ("cp_clocks_format_into", "out_ret=0;", '&mut [0;64],0.,0.,0.,b"timer",false'),
    "live_time.eq": ("cp_clocks_fields", "out_ret=false;", '&[0,0,0,1],&[0,0,0,1],b"/",b"/"'),
    "live_time.default": ("cp_time_context", "if defaults {meta[0]=17f64.to_bits();}", 'true,0,0,b"",b"",&mut [0;4],&mut [0;9]'),
    "live_time.from_host_facts": ("cp_time_context", "if !defaults {meta[0]=17f64.to_bits();}", 'false,0,0,b"ab",b"c",&mut [0;4],&mut [0;9]'),
    "live_time.due": ("cp_live_times_due", None, "&[0],&mut [0]"),
    "live_time.has_text": ("cp_live_times_has_text", None, "&[0],0"),
    "live_time.stage": ("cp_session_present", "if out_ret==11 {out_ret=0;}", "&[0],&[0],0,&mut [0;5],&mut [0;8]"),
}


def stock_returns(body, file):
    # Compiled separately with the stock layouts. Derived equality has
    # no body in the source, so wrap the operator in the probe itself.
    if file=="live_time":
        body=body.replace("ctx == other", "stock_eq(&ctx, &other)")
        body+="\nfn stock_eq(a: &TimeContext,b: &TimeContext)->bool {a==b}\n"
    for name in SKIPS[file]:
        entry=file+"."+name
        binding,_,args=REPLIES[entry]
        method={"eq":"stock_eq","timer_boot_error":"init"}.get(name,name)
        start=re.search(r'\bfn '+method+r'\b',body).end()
        brace=body.index('{',start)+1
        call=f'''
        if std::env::var("CP_CLOCK_STOCK").as_deref()==Ok("{entry}") {{
            let _=crate::clock_abi::{binding}({args}).unwrap();
            eprintln!("DISCARDED {entry}");
        }}
'''
        body=body[:brace]+call+body[brace:]
    return body


def instrument(body, file):
    # Derive the entry set after the provider substitutions. project()
    # is the internal slot projection, with no Rust entry of its own.
    public=set(re.findall(r"\bpub(?:\(\w+\))? fn (\w+)",body.split("#[cfg(test)]\nmod tests")[0]))
    public.discard("project")
    public.update(re.findall(r"\bfn (timer_boot_error)\b",body))
    if file=="live_time":
        public.update(re.findall(r"\bfn (default|eq|english)\b",body))
    assert public==SKIPS[file].keys(), (file, public ^ SKIPS[file].keys())
    assert {file+"."+n for n in public}=={n for n in REPLIES if n.startswith(file+".")}
    for name, result in SKIPS[file].items():
        start = re.search(r'\bfn '+name+r'\b',body).end()
        brace = body.index('{',start)+1
        skip = f'\nif std::env::var("CP_CLOCK_SKIP").as_deref()==Ok("{file}.{name}") {{ return {result}; }}\n'
        body = body[:brace]+skip+body[brace:]
    return body


def publication_faults(root):
    # Both cases deliver an empty image instead of the non-empty candidate.
    # Only the second case actually enters K with the candidate first.
    path=root/"src/live_bridge.rs"
    body=path.read_text()
    for marker, fault, count in [
        ("let status = host.send(0, 0,", "skip", 1),
        ("let split = ctx.locale.len() as u64;", "skip", 1),
        ("Ok(Self(alloc::rc::Rc::new", "reply", 2),
    ]:
        assert body.count(marker)==count
        body=body.replace(marker, f'''if rows.len() > 1 && std::env::var("CP_PUBLISH_FAULT").as_deref() == Ok("{fault}") {{
            return Self::new([0; 4], &mut [], &mut [0], &mut []);
        }}
        '''+marker)
    marker="        match status {"
    assert body.count(marker)==1
    body=body.replace(marker, '        if op==4 && std::env::var("CP_CLOCK_POISON").as_deref()==Ok("live_time.has_text") { return false; }\n'+marker)
    path.write_text(body)


def answers(log):
    return [s.split("PROBE ",1)[1] for s in log.splitlines() if "PROBE " in s]


def trace_bindings(abi):
    # Mark successful returns *after* the actual FFI call. This is separate
    # from the adapter instrumented with early returns.
    path = abi / "clocks.rs"
    traced, n = re.subn(r"(let st = unsafe \{ laser_(cp_\w+)\(.*?\) \};\s+LaserError::from_status\(st\)\?;)",
                        r'\1\n    eprintln!("KCALL \2");', path.read_text())
    assert n
    for entry,(binding,change,_) in REPLIES.items():
        if change:
            marker=f'eprintln!("KCALL {binding}");'
            assert traced.count(marker)==1, binding
            traced=traced.replace(marker, marker+f'\n    if std::env::var("CP_CLOCK_POISON").as_deref()==Ok("{entry}") {{ {change} }}')
    (abi / "probe.rs").write_text(traced)


LIVE = set("""cp_clocks_instant cp_clocks_fields cp_clocks_field_page cp_clocks_paged cp_clocks_format_into cp_time_context cp_clocks_context_chunk cp_clocks_stage_stream
              cp_live_op_0 cp_live_op_1 cp_live_op_2 cp_live_op_3 cp_live_op_4 cp_clocks_layout cp_live_times_begin cp_live_times_observe
              cp_clocks_prune cp_live_times_stage_context cp_session_present cp_clocks_present_open
              cp_clocks_present_reply cp_session_live_count cp_session_live_width cp_live_op_5 cp_live_op_6 cp_live_op_7""".split())
TIMERS = set("""cp_clocks_virtual_frame cp_clocks_interval cp_clocks_beat_after cp_clocks_batch
                cp_clocks_requests cp_clocks_init cp_clocks_eval cp_gate_step cp_clocks_apply
                cp_clocks_due cp_clocks_step cp_clocks_invoke cp_clocks_finish cp_reschedule_live
                cp_timer_op_129 cp_timer_op_130 cp_timer_op_131 cp_timer_op_132 cp_timer_op_133
                cp_timer_op_134 cp_timer_op_135 cp_timer_op_136 cp_session_run cp_session_image
                cp_session_image_candidate cp_clocks_boot_wire cp_clocks_direct""".split())


def require_calls(required, observed):
    if required - observed:
        raise RuntimeError("no K return from " + ", ".join(sorted(required-observed)))


def build_probe(dest):
    cmd=["cargo","test","--offline","--locked","-p","exact-core-plan","--lib","--no-run","--message-format=json"]
    build=run(cmd,cwd=dest,text=True,stdout=subprocess.PIPE,timeout=5400)
    if build.returncode:
        for line in build.stdout.splitlines():
            msg=json.loads(line).get("message",{})
            if msg.get("level")=="error":
                print(msg.get("rendered",""))
        build.check_returncode()
    binaries=[row["executable"] for row in map(json.loads,build.stdout.splitlines())
              if row.get("executable") and row["target"]["name"]=="exact_core_plan"]
    binary,=binaries
    return cmd,binary


def require_dependency(expected, observed, entry):
    if expected==observed:
        raise RuntimeError(f"ignored K result in {entry}")


def controls(dest, expected, results, rust, abi):
    from integrate import prepare
    def probe(skip="", name="cp_clock_probe_", **faults):
        proc=run([binary,name,"--test-threads=1","--nocapture"],cwd=dest,
                 env=dict(os.environ, CP_CLOCK_SKIP=skip, **faults),stdout=subprocess.PIPE,stderr=subprocess.PIPE,
                 text=True,timeout=60)
        if proc.returncode:
            raise RuntimeError(f"{skip} probe failed: {proc.stdout[-1200:]} {proc.stderr[-400:]}")
        if "CP_CLOCK_STOCK" in faults:
            return answers(proc.stdout),set(re.findall(r"DISCARDED ([\w.]+)",proc.stderr))
        return answers(proc.stdout),set(re.findall(r"KCALL (cp_\w+)",proc.stderr))
    # The control has the original Rust state layout and operations.
    # Ask just one entry at a time to call K and ignore the result.
    prepare(rust,dest,"discard",abi)
    cmd,binary=build_probe(dest)
    discarded=[]
    for entry in REPLIES:
        observed,calls=probe(CP_CLOCK_STOCK=entry)
        if observed!=expected or calls!={entry}:
            raise RuntimeError(f"invalid Rust return control {entry} {calls} {observed}")
        try:
            require_dependency(expected,observed,entry)
        except RuntimeError:
            discarded.append(entry)
        else:
            raise RuntimeError(f"Rust return survived {entry}")
    prepare(rust,dest,"probe",abi)
    cmd,binary=build_probe(dest)
    got,_=probe()
    if not expected or expected!=got:
        raise RuntimeError(f"adapter mismatch {expected} vs {got}")
    live,lcalls=probe(name="live_time::cp_clock_probe_")
    timer,tcalls=probe(name="timers::cp_clock_probe_")
    require_calls(LIVE,lcalls)
    require_calls(TIMERS,tcalls)
    assert live and timer and got==live+timer
    # Link the same probes against the original LiveTimes in a separate
    # test-only module. Answers must match and the call check must reject it.
    stock,scalls=probe(name="cp_stock_probe_")
    if stock!=live or scalls:
        raise RuntimeError(f"invalid stock bypass control {stock}, {scalls}")
    try:
        require_calls(LIVE,scalls)
    except RuntimeError as err:
        rejection=str(err)
    else:
        raise RuntimeError("pure Rust lived through the K call check")
    refused=[]
    for file,names in SKIPS.items():
        for name in names:
            skip=file+"."+name
            if probe(skip)[0]==expected:
                raise RuntimeError("skipped adapter entry survived: "+skip)
            refused.append(skip)
    consumed=[]
    for entry in REPLIES:
        env={"CP_CLOCK_POISON":entry}
        if entry=="timers.apply":
            env["CP_TIMER_FAULT"]="reply"
        if entry=="live_time.due":
            env["CP_LIVE_FAULT"]="reply"
        observed,_=probe(**env)
        require_dependency(expected,observed,entry)
        consumed.append(entry)
    faults_refused=[]
    for variable, values in {"CP_PUBLISH_FAULT": ["skip","reply"],
                             "CP_LIVE_FAULT": ["skip","reply"], "CP_TIMER_FAULT": ["skip","reply"],
                             "CP_IMAGE_FAULT": ["skip","reply","candidate"], "CP_RUN_FAULT": ["skip","reply"]}.items():
        for value in values:
            if probe(**{variable:value})[0]==expected:
                raise RuntimeError(f"surviving owner fault {variable}={value}")
            faults_refused.append(f"{variable}={value}")
    results.append(dict(command=" ".join(cmd),mode="adapter controls",exit=0,
                        probe="$BINARY <filter> --test-threads=1 --nocapture",
                        filters=["cp_clock_probe_","live_time::cp_clock_probe_","timers::cp_clock_probe_","cp_stock_probe_"],
                        live_returns=sorted(lcalls),timer_returns=sorted(tcalls),rust_bypass_rejected=rejection,
                        entries=len(REPLIES),rust_returns_refused=discarded,altered_replies_refused=consumed,
                        observed=got,skips_refused=refused,owner_faults_refused=faults_refused))
    print("adapter entries, skips, Rust returns, altered replies",len(REPLIES),len(refused),len(discarded),len(consumed),rejection,flush=True)
