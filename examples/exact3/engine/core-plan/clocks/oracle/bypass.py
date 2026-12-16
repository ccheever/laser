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
                   init="Ok(())", gate_step="Ok(port::TimerBatch::default())", apply="()",
                   due="None", step="Ok(Vec::new())", reschedule_live="()"),
    "live_time": dict(instant="false", english="None", default="Self {epoch_at_zero:0.,utc_offset:0.,locale:String::new(),time_zone:String::new()}",
                      from_host_facts="Self::default()", due="None", has_text="false",
                      stage="Ok((self.clone(), false))")
}


def instrument(body, file):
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
    for marker, fault in [("let status = host.send(0, 0,", "skip"), ("Ok(Self(alloc::rc::Rc::new", "reply")]:
        assert body.count(marker)==1
        body=body.replace(marker, f'''if rows.len() > 1 && std::env::var("CP_PUBLISH_FAULT").as_deref() == Ok("{fault}") {{
            return Self::new([0; 4], &mut [], &mut [0], &mut []);
        }}
        '''+marker)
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
    (abi / "probe.rs").write_text(traced)


LIVE = set("""cp_clocks_instant cp_clocks_format_into cp_time_context cp_clocks_context_chunk cp_clocks_stage_stream
              cp_live_op_0 cp_live_op_1 cp_live_op_2 cp_live_op_3 cp_live_op_4 cp_clocks_layout cp_live_times_begin cp_live_times_observe
              cp_clocks_prune cp_live_times_stage_context cp_clocks_advance""".split())
TIMERS = set("""cp_clocks_virtual_frame cp_clocks_interval cp_clocks_beat_after cp_clocks_batch
                cp_clocks_requests cp_clocks_init cp_clocks_eval cp_gate_step cp_clocks_apply
                cp_clocks_due cp_clocks_step cp_clocks_invoke cp_clocks_finish cp_reschedule_live
                cp_timer_op_129 cp_timer_op_130 cp_timer_op_131 cp_timer_op_132 cp_timer_op_133
                cp_timer_op_134 cp_timer_op_135 cp_timer_op_136 cp_session_run cp_session_image
                cp_session_image_candidate cp_clocks_boot_error cp_clocks_direct""".split())


def require_calls(required, observed):
    if required - observed:
        raise RuntimeError("no K return from " + ", ".join(sorted(required-observed)))


def controls(dest, expected, results):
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
    def probe(skip="", name="cp_clock_probe_", **faults):
        proc=run([binary,name,"--test-threads=1","--nocapture"],cwd=dest,
                 env=dict(os.environ, CP_CLOCK_SKIP=skip, **faults),stdout=subprocess.PIPE,stderr=subprocess.PIPE,
                 text=True,timeout=60)
        if proc.returncode:
            raise RuntimeError(f"{skip} probe failed: {proc.stdout[-1200:]} {proc.stderr[-400:]}")
        return answers(proc.stdout),set(re.findall(r"KCALL (cp_\w+)",proc.stderr))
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
                        observed=got,skips_refused=refused,owner_faults_refused=faults_refused))
    print("adapter skips refused",len(refused),rejection,flush=True)
