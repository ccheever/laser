"""Compare the adapter with the original Rust, then skip each entry separately."""
import json
import os
from pathlib import Path
import re
import subprocess

# The return path skips the complete entry, including every K call.
SKIPS = {
    "timers": dict(virtual_frame="0.", row_interval="0.", beat_after="0.",
                   init="Ok(())", gate_step="Ok(Vec::new())", apply="()",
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


def answers(log):
    return [s.split("PROBE ",1)[1] for s in log.splitlines() if "PROBE " in s]


def controls(dest, expected, results):
    cmd=["cargo","test","--offline","--locked","-p","exact-core-plan","--lib","--no-run","--message-format=json"]
    data=subprocess.check_output(cmd,cwd=dest,text=True)
    binaries=[row["executable"] for row in map(json.loads,data.splitlines())
              if row.get("executable") and row["target"]["name"]=="exact_core_plan"]
    binary,=binaries
    def probe(skip):
        proc=subprocess.run([binary,"cp_clock_probe_","--test-threads=1","--nocapture"],cwd=dest,
                            env=dict(os.environ, CP_CLOCK_SKIP=skip),capture_output=True,text=True,timeout=60)
        if proc.returncode:
            raise RuntimeError(f"{skip} probe failed: {proc.stdout[-1200:]} {proc.stderr[-400:]}")
        return answers(proc.stdout)
    got=probe("")
    if not expected or expected!=got:
        raise RuntimeError(f"adapter mismatch {expected} vs {got}")
    refused=[]
    for file,names in SKIPS.items():
        for name in names:
            skip=file+"."+name
            if probe(skip)==expected:
                raise RuntimeError("skipped adapter entry survived: "+skip)
            refused.append(skip)
    results.append(dict(command=" ".join(cmd),mode="adapter controls",exit=0,
                        probe="$BINARY cp_clock_probe_ --test-threads=1 --nocapture",
                        observed=got,skips_refused=refused))
    print("adapter skips refused",len(refused),flush=True)
