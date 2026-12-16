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
    extra(pkg,oracle)
    return ["--lib","--test","apps","--test","deadlines","--test","http_transport","--test","native_views","--test","ibex_carrier"]


def transport(pkg,oracle):
    path=pkg/"src/http.rs"
    s=path.read_text().replace("let id = self.next_id;", """let x=self.snapshot_ids(exchange.info().ticket);
        let id = self.next_id;""",1)
    s=s.replace("body: request.body.clone(),\n        });","""body: request.body.clone(),
        });
        crate::ah_trace::emit(20,&x,&self.snapshot_ids(id));""",1)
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
    path.write_text(s+"\n"+(oracle/"deadlines.rs").read_text())


def local(pkg,oracle):
    p=pkg/"src/local_calls.rs"
    s=p.read_text()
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
    src = pkg/"src"
    def adapter(name):
        return (oracle/"adapter"/(name+".rs")).read_text()
    p=src/"clipboard.rs"
    content=p.read_text()
    p.write_text(content[content.index("#[derive"):content.index("#[derive(Default)]")]+
                 adapter("clipboard")+content[content.index("#[cfg(test)]"):])
    p=src/"http.rs"
    content=p.read_text()
    p.write_text(content[:content.index("pub(crate) struct QueueTransport")]+adapter("http"))
    (src/"ah_marshal.rs").write_text((oracle/"marshal.rs").read_text())
    p=src/"lib.rs"
    p.write_text(p.read_text().replace("std::mem::take(&mut self.transport.started)","self.transport.take()")
                 .replace("std::mem::take(&mut self.transport.aborted)","self.transport.cancelled()")
                 .replace("d.live_installed = true;", "d.clock.edit(|st|crate::ah_k::ah_deadlines_install_live_clock(st,true).unwrap());")
                 .replace("self.transport.exchanges.remove(&id)","self.transport.retire(id,false)")+"\nmod ah_marshal;\n")
    p=src/"deadlines.rs"
    content=p.read_text()
    p.write_text(content[:content.index("/// Session-scoped")]+
                 content[content.index("/// Snapshot returned"):content.index("impl Session {")]+adapter("deadlines"))
    p=src/"local_calls.rs"
    content=p.read_text()
    p.write_text(content[:content.index("#[derive(Default)]")]+
                 content[content.index("fn unavailable"):content.index("impl LocalCalls")]+adapter("local_calls"))
    return FAULTS


TARGETS=["--lib","--test","apps","--test","deadlines","--test","http_transport","--test","native_views"]
FAULTS={}
for name,default in [("observe","false"),("active_ticket","0"),("push","0"),("next","-3"),("finish","false")]:
    FAULTS["ah_clipboard_"+name]=(default,"exact_android","one_acknowledgement_releases")
for name,default,case in [
    ("encode_http_requests","0","http_requests_round_trip"),
    ("encode_http_headers","0","android_http_headers_aborts"),
    ("decode_http_headers","0","android_http_headers_aborts"),
    ("launch_requests","0","android_http_headers_aborts"),
    ("launch_urls","true","a_launch_get_with_its_own_headers"),
    ("start","0","android_http_headers_aborts"),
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

for operation in ("alarm_stage", "alarm_read", "alarm_post", "clock_sample"):
    FAULTS["ah_"+operation]=("false","deadlines","repeating_every_timer_ticks")
FAULTS["ah_alarm_release"]=("true","deadlines","ah_stale_then_due_without_query")
FAULTS["ah_clock_verdict"]=("5","deadlines","repeating_every_timer_ticks")
FAULTS["ah_deadlines_install_live_clock"]=("false","deadlines","intervening_press_never")
FAULTS["ah_http_preload_stands_in"]=("false","apps","a_launch_get_with_its_own_headers")
FAULTS["ah_http_failure_kind_from_wire"]=("0","deadlines","ah_pause_at_due_time")
FAULTS["ah_deadlines_set_clock_paused"]=("false","deadlines","ah_pause_at_due_time")
CHANGES=[
    ("if st[5]==0xffffffffffffffff: return -3","if true: return -3"),
    ("if n>256:", "if n>=256:"),
    ("if size>data.len-pos:", "if size>=data.len-pos:"),
    ("if kind==1 or kind==2:", "if kind==1 and kind==2:"),
    ("if requests and i==id:", "if false:"),
    ("if aborting and st[pos+2]==0:", "if false:"),
    ("if method.len==4 and method.eq_at(0,b\"POST\"):", "if false:"),
    ("if st[6]==0 or st[7]!=token:", "if st[6]==0 or st[7]==token:"),
    ("if result!=st[12]:","if result==st[12]:"),
    ("if phase!=2: return false","if phase==2: return false"),
    ("if admitted[i]!=0: continue","if admitted[i]==0: continue"),
    ("released[0]=st[at+1]","released[0]=0"),
]

def extra(pkg,oracle):
    with (pkg/"src/local_calls.rs").open("a") as out:
        out.write("""
#[test]
fn ah_local_script_serial() {
    let mut calls = LocalCalls::default();
    assert_eq!((calls.next(), calls.next()), (1, 2));
}
""")
    if "fn retired(" in (pkg/"src/local_calls.rs").read_text():
        with (pkg/"src/local_calls.rs").open("a") as out:
            out.write("""
#[test]
fn ah_prune_revoked_scripts() {
    assert_eq!(LocalCalls::retired(&[1, 4, 9], &[0, 1, 0]), vec![1, 9]);
}
""")
    apps = pkg/"tests/apps.rs"
    src = apps.read_text()
    case = src[src.index("#[test]\nfn android_http_headers_aborts"):]
    case = case[:case.index("    let first = rs.take_http_requests();")].replace("fn android_http_headers_aborts", "fn ah_before_dispatch")
    apps.write_text(src+case+"""
    assert!(rs.open_url_at("/other", 50));
    assert!(rs.take_aborted_http().is_empty());
    let next = rs.take_http_requests();
    assert_eq!(next.len(), 1);
    assert_eq!(next[0].url, "https://r.example/b");
}
""")
    with (pkg/"tests/deadlines.rs").open("a") as out:
        out.write("\n"+(oracle/"extra.rs").read_text())

for name,default in [
    ("activate","false"),("route","0"),("issue","0"),("drain","false"),
    ("calls_take_local_calls","0"),("calls_publish_local_sample","false"),
]:
    FAULTS["ah_local_"+name]=(default,"native_views","local_stream_preserves")
FAULTS["ah_local_calls_complete_local_call"]=("0","native_views","local_presentation_activation")

FAULTS["ah_local_next"]=("0","exact_android","ah_local_script_serial")

for name in ("call_reserve", "call_output", "slot_find", "slot_change", "sample_next"):
    FAULTS["ah_"+name]=("0","native_views","local_stream_preserves")
FAULTS["ah_local_resume"]=("0","native_views","local_presentation_activation")
FAULTS["ah_script_prune"]=("0","exact_android","ah_prune_revoked_scripts")
for name in ("exchange_size","exchange_pending","cancel_enqueue","cancel_take","packet_start"):
    FAULTS["ah_"+name]=("0","apps","android_http_headers_aborts")
for name in ("cancel_init","packet_reset","packet_read"):
    FAULTS["ah_"+name]=("false","apps","android_http_headers_aborts")
FAULTS["ah_packet_retire"]=("false","apps","ah_before_dispatch")
