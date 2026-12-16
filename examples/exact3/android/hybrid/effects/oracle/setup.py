WASM_TEST_FLAGS=["--wasm-ld-arg=-zstack-size=524288"]

def prepare(pkg, oracle):
    clip = pkg / "src/clipboard.rs"
    text = clip.read_text()
    for name in ("observe", "push", "next", "active_ticket", "finish"):
        text = text.replace("pub fn "+name+"(", "pub fn rust_"+name+"(")
    text = text.replace("let mut writes = Writes::default();", "crate::ah_trace::emit(0,&[],&[]); let mut writes = Writes::default();")
    clip.write_text(text+"\n"+(oracle/"clipboard.rs").read_text())
    path = pkg / "src/http.rs"
    text = path.read_text()
    for name in ("decode_http_headers","encode_http_headers","encode_http_requests",
                 "preload_stands_in","failure_kind_from_wire","launch_requests","launch_urls"):
        text = text.replace("pub fn "+name+"(", "pub fn rust_"+name+"(")
    path.write_text(text+"\n"+(oracle/"http.rs").read_text())
    (pkg/"src/ah_marshal.rs").write_text((oracle/"marshal.rs").read_text())
    with (pkg/"src/lib.rs").open("a") as sink:
        sink.write("mod ah_marshal;\n")
    transport(pkg,oracle)
    timers(pkg,oracle)
    local(pkg,oracle)
    import os
    from pathlib import Path
    fragments=oracle/"adapter/fragments.rs"
    (Path(os.environ["TMPDIR"])/"pieces.rs").write_text(fragments.read_text())
    extra(pkg,oracle,capture=True)
    return ["--lib","--test","apps","--test","deadlines","--test","http_transport","--test","native_views","--test","ibex_carrier","--test","ah_promises"]


def transport(pkg,oracle):
    path=pkg/"src/http.rs"
    s=path.read_text().replace("let id = self.next_id;", """let x=self.snapshot_ids(exchange.info().ticket);
        let id = self.next_id;""",1)
    s=s.replace("body: request.body.clone(),\n        });","""body: request.body.clone(),
        });
        crate::ah_trace::emit(20,&x,&self.snapshot_ids(id));
        observe_frame(request,self.started.last().unwrap());""",1)
    s=s.replace("let ticket = exchange.info().ticket;", """let ticket = exchange.info().ticket;
        let x=self.snapshot_ids(ticket);
        let n=self.aborted.len();""",1)
    s=s.replace("self.aborted.push(id);\n            }\n        }","""self.aborted.push(id);
            }
        }
        let emitted=self.aborted.get(n).copied().unwrap_or(0);
        crate::ah_trace::emit(23,&x,&self.snapshot_ids(emitted));""",1)
    path.write_text(s)
    path=pkg/"src/lib.rs"
    path.write_text(path.read_text().replace("std::mem::take(&mut self.transport.started)","self.transport.trace_take()")
                    .replace("self.transport.exchanges.remove(&id)","self.transport.trace_remove(id)"))


def timers(pkg,oracle):
    path=pkg/"src/deadlines.rs"
    s=path.read_text().replace("pub fn next_deadline(&mut self)", "fn original_next(&mut self,sample:&mut u64)")
    s=s.replace("self.deadline.clock.now_ms().max(arm.time.now_ms)", """let t=self.deadline.clock.now_ms();
            *sample=t.to_bits();
            t.max(arm.time.now_ms)""")
    s=s.replace("pub fn wake_deadline(&mut self, token: u64, loader_now_ms: u64)", "fn original_wake(&mut self, token:u64,loader_now_ms:u64, events:&mut Vec<u64>,target:&mut u64)")
    s=s.replace("let mut refused = false;", "events.extend([1,before_turns as u64,0]); let mut refused = false;")
    for op in (2,5):
        s=s.replace("match self.engine.run() {", f"let v=self.engine.run(); events.extend([{op},trace_verdict(&v),0]); match v {{",1)
    s=s.replace("if target_ms < arm.time.at_ms {","""events.extend([3,current_now.to_bits(),sample_ms.to_bits()]);
        *target=target_ms.to_bits();
        if target_ms < arm.time.at_ms {""")
    s=s.replace("match verdict {","events.extend([4,trace_verdict(&verdict),0]); match verdict {")
    s=s.replace("let recorded = self.engine.next_turn_index() != before_turns;", """let after=self.engine.next_turn_index();
        events.extend([6,after as u64,0,7,0,0]);
        let recorded=after!=before_turns;""")
    path.write_text(s+"\n"+(oracle/"deadlines.rs").read_text()+"\n"+(oracle/"clock.rs").read_text())


def local(pkg,oracle):
    p=pkg/"src/local_calls.rs"
    s=p.read_text()
    s=s.replace("let activated = if activation", """let modules=plan.modules.iter().map(|m|plan.str(plan.sources[m.source.0 as usize].name));
                trace_name(modules,&call.source,plan.module_named(&call.source).map(|row|plan.modules.iter().position(|m|std::ptr::eq(m,row)).unwrap()));
                let names=plan.mutations.iter().map(|m|plan.str(m.name));
                trace_name(names,&call.target,plan.mutations.iter().position(|m|plan.str(m.name)==call.target));
                let activated = if activation""")
    s=s.replace("let id = self.next();","""let mut x=crate::ah_trace::words(&[self.serial,activation,package.len() as u64,name.len() as u64]);
        x.extend(package.as_bytes()); x.extend(name.as_bytes()); x.extend(args);
        let id=self.next();""",1).replace("self.pending.push((id, frame));","crate::ah_trace::emit(40,&x,&frame); self.pending.push((id,frame));")
    s=s.replace("let mut bytes = Vec::new();","""let mut x=calls.trace_table();
        for cap in calls.active.values(){ x.push(self.engine.check_reply_admitted(cap).is_ok() as u8); }
        let mut bytes=Vec::new();""",1)
    s=s.replace("        bytes\n    }","        crate::ah_trace::emit(41,&x,&bytes); bytes\n    }",1)
    s=s.replace("pub fn publish_local_sample(&mut self, id: u64, sequence: u64, bytes: &[u8])","fn trace_sample(&mut self,id:u64, sequence:u64, bytes:&[u8],passed:&mut bool)")
    s=s.replace("let Ok(value) =", "*passed=true; let Ok(value) =")
    s=s.replace("self.local_calls.active.remove(&id)", "self.trace_consume(id)")
    p.write_text(s+"\n"+(oracle/"local.rs").read_text())


def install(pkg, oracle):
    import subprocess
    import sys
    subprocess.run([sys.executable,oracle/"launch.py",pkg.resolve()],check=True)
    src = pkg/"src"
    def adapter(name):
        return (oracle/"adapter"/(name+".rs")).read_text()
    (src/"ah_effect_loans.rs").write_text(adapter("loans"))
    with (src/"lib.rs").open("a") as out:
        out.write("\nmod ah_effect_loans;\n")
    p=src/"clipboard.rs"
    content=p.read_text()
    p.write_text(content[content.index("#[derive"):content.index("#[derive(Default)]")]+
                 adapter("clipboard")+content[content.index("#[cfg(test)]"):])
    p=src/"http.rs"
    content=p.read_text()
    for unused in ("exact_plan::launch_set::LaunchSet","exact_plan::Plan","std::collections::BTreeMap"):
        content=content.replace("use "+unused+";\n","")
    p.write_text(content[:content.index("pub(crate) struct QueueTransport")]+adapter("http")+adapter("assign")+adapter("fragments"))
    (src/"ah_marshal.rs").write_text((oracle/"marshal.rs").read_text())
    p=src/"lib.rs"
    p.write_text(p.read_text().replace("std::mem::take(&mut self.transport.started)","self.transport.take()")
                 .replace("std::mem::take(&mut self.transport.aborted)", "self.transport.take_aborts()")
                 .replace("let mut d = deadlines::DeadlineState::default();","let d = deadlines::DeadlineState::default();")
                 .replace("d.live_installed = true;", "d.clock.edit(|st|crate::ah_k::ah_deadlines_install_live_clock(st,true).unwrap());")
                 .replace("self.transport.exchanges.remove(&id)","self.transport.retire(id,false)")+"\nmod ah_marshal;\n")
    p=src/"deadlines.rs"
    content=p.read_text()
    p.write_text(content[:content.index("/// Session-scoped")]+
                 content[content.index("/// Snapshot returned"):content.index("impl Session {")]+adapter("deadlines"))
    p=src/"local_calls.rs"
    content=p.read_text()
    content=content.replace("use std::collections::BTreeMap;\n","")
    p.write_text(content[:content.index("#[derive(Default)]")]+
                 adapter("local_calls")+adapter("value"))
    import os
    import runpy
    controls = FAULTS.copy()
    if os.environ.get("AH_EFFECTS_JOINED"):
        for group in ("flight","session"):
            sibling=oracle.parents[1]/group/"oracle"
            entries=runpy.run_path(str(sibling/"setup.py"))["install"](pkg,sibling)
            controls.update(entries)
    return controls


TARGETS=["--no-fail-fast"]
FAULTS={}
for name,default in [("observe","false"),("active_ticket","0"),("push","0"),("next","-3"),("finish","false")]:
    FAULTS["ah_clipboard_"+name]=(default,"exact_android","one_acknowledgement_releases")
for name,default,case in [
    ("encode_http_requests","0","http_requests_round_trip"),
    ("encode_http_headers","0","android_http_headers_aborts"),
    ("decode_http_headers","0","android_http_headers_aborts"),
    ("launch_requests","0","android_http_headers_aborts"),
    ("offer_url","1","a_launch_get_with_its_own_headers"),
    ("begin","0","android_http_headers_aborts"),
    ("unpack","0","android_http_headers_aborts"),
    ("take_aborts","0","back_retires_the_old_request"),
    ("dispatch","0","android_http_headers_aborts"),
    ("retire","0","android_http_headers_aborts"),
]:
    FAULTS["ah_http_"+name]=(default,"apps",case)
for name,default in [
    ("deadlines_install_live_clock","false"),
    ("deadlines_now","0"),
    ("deadlines_set_test_clock_ms","false"),
    ("deadlines_next_deadline","0"),
    ("deadlines_wake_deadline","0"),
    ("deadline_step","0"),
]:
    FAULTS["ah_"+name]=(default,"deadlines","repeating_every_timer_ticks")

FAULTS["ah_deadlines_install_live_clock"]=("false","deadlines","intervening_press_never")
FAULTS["ah_http_preload_stands_in"]=("false","apps","a_launch_get_with_its_own_headers")
FAULTS["ah_http_failure_kind_from_wire"]=("0","ah_probes","ah_pause_at_due_time")
FAULTS["ah_deadlines_set_clock_paused"]=("false","ah_probes","ah_pause_at_due_time")
for entry,answer in [("ah_alarm_post","false"),("ah_clock_sample","false"),("ah_clock_verdict","5")]:
    FAULTS[entry]=(answer,"deadlines","repeating_every_timer_ticks")
for entry,answer in [("ah_exchange_pending","0"),("ah_packet_start","u64::MAX"),("ah_packet_read","false"),("ah_packet_retire","false")]:
    FAULTS[entry]=(answer,"apps","android_http_headers_aborts")
CHANGES=[
    ("let fraction=i64_to_f64(as_i64(sample.nanos))/1000000000.0", "let fraction=0.0"),
    ("if present: ah_arm_install(edit s:,owner:)","if not present: ah_arm_install(edit s:,owner:)"),
    ("dst[1]=f64_to_bits(time.now_ms)","dst[1]=f64_to_bits(time.at_ms)"),
    ("if st[5]==0xffffffffffffffff: return -3","if true: return -3"),
    ("if n>256:", "if n>=256:"),
    ("if size>data.len-pos:", "if size>=data.len-pos:"),
    ("if kind==1 or kind==2:", "if kind==1 and kind==2:"),
    ("if requests and i==id:", "if false:"),
    ("if publish: release[1]=1", "if false: release[1]=1"),
    ("if not publish: return 0","if publish: return 0"),
    ("index[7]=row.body_len", "index[7]=0"),
    ("if method.len==4 and method.eq_at(0,b\"POST\"):", "if false:"),
    ("if not ah_arm_find(s: slot,token:):", "if ah_arm_find(s: slot,token:):"),
    ("if result!=st[12]:","if result==st[12]:"),
    ("if phase!=2: return false","if phase==2: return false"),
    ("if admitted[i]!=0: continue","if admitted[i]==0: continue"),
    ("released[0]=st[at+1]","released[0]=0"),
    ("if phase==2 and reply<=1: return 1","if phase==2 and reply<1: return 1"),
    ("if op==4 and value==0:", "if op==4 and value==1:"),
    ("if cursor[1]==cursor[2]: cursor[0]=3","if cursor[1]!=cursor[2]: cursor[0]=3"),
    ("if resume:\n\t\tif data: return 3","if not resume:\n\t\tif data: return 3"),
    ("if reply==0: s.op=4", "if reply!=0: s.op=4"),
]

def extra(pkg,oracle,capture=False):
    (pkg/"tests/ah_promises.rs").write_text((oracle/"promises.rs").read_text())
    with (pkg/"src/local_calls.rs").open("a") as out:
        out.write("""
#[test]
fn ah_local_script_serial() {
    let mut calls = LocalCalls::default();
    assert_eq!((calls.next(), calls.next()), (1, 2));
}
""")
    large=(oracle/"large.rs").read_text()
    if capture:
        large=large.replace("encode_http_", "rust_encode_http_")
    with (pkg/"src/http.rs").open("a") as out:
        out.write(large)
    deadlines = pkg/"tests/deadlines.rs"
    if not capture:
        # Bring the value decoder under the same generated-binding bypass
        # controls as the main library. Only the test package uses switch.rs.
        from pathlib import Path
        import os
        work=Path(os.environ["TMPDIR"])
        lib=pkg/"src/lib.rs"
        decl=next(line for line in lib.read_text().splitlines() if "mod values_k " in line)
        lib.write_text(lib.read_text().replace(decl, "pub(crate) use ah_k::values_k;"))
        with (work/"abi/hybrid.rs").open("a") as out:
            out.write("\n#[allow(unsafe_code, unused_imports)] pub(crate) mod values_k {\n")
            out.write((work/"effects-providers/values.rs").read_text())
            out.write("\n}\n")
        with (pkg/"src/local_calls.rs").open("a") as out:
            out.write((oracle/"slots.rs").read_text() + (oracle/"samples.rs").read_text())
    if capture:
        with (pkg/"src/local_calls.rs").open("a") as out:
            out.write((oracle/"stock_slots.rs").read_text())
        with deadlines.open("a") as out:
            out.write("\n"+(oracle/"extra.rs").read_text())
    else:
        preamble = deadlines.read_text().split("const ONE_SHOT_APP")[0]
        (pkg/"tests/ah_probes.rs").write_text(preamble+(oracle/"extra.rs").read_text())

for name,default in [
    ("lookup","-1"),("activate","false"),("route","0"),("issue","0"),("drain","false"),
    ("calls_take_local_calls","0"),("sample","0"),
]:
    FAULTS["ah_local_"+name]=(default,"native_views","local_stream_preserves")
FAULTS["ah_local_calls_complete_local_call"]=("0","native_views","local_presentation_activation")

FAULTS["ah_local_next"]=("0","exact_android","ah_local_script_serial")


FAULTS["ah_local_result"]=("0","native_views","local_presentation_activation")
FAULTS["ah_local_failure"]=("0","exact_android","ah_carrier_loans")
for entry in ("ah_call_reserve","ah_call_output"):
    FAULTS[entry]=("0","native_views","local_stream_preserves")
for entry in ("ah_slot_find","ah_slot_change","ah_local_finish"):
    FAULTS[entry]=("0","ah_promises","ah_simultaneous_requests")
FAULTS["ah_http_piece"]=("0","exact_android","ah_large_frames")
FAULTS["plan_values_decode_abi"]=("0","native_views","local_stream_preserves")
FAULTS["ah_script_prune"]=("0","exact_android","ah_carrier_loans")
FAULTS["ah_local_batch"]=("6","native_views","local_stream_preserves")
FAULTS["ah_local_advance"]=("0","ah_promises","ah_simultaneous_requests")


def provider_evidence(work):
    import json
    from pathlib import Path
    import os
    import subprocess
    cmd = ["cargo","tree","--locked","--offline","--workspace","-i","exact-android","--depth","1"]
    output = subprocess.check_output(cmd,cwd=os.environ["RUST_TREE"],text=True)
    return dict(launch=json.loads((work/"effects-providers/providers.json").read_text()),
                workspace_dependents=len(output.strip().splitlines())-1, command=" ".join(cmd))
