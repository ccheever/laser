TARGETS=["--lib","--test","flight_1247","--test","defect_inactive_route_paint_through","--test","defect_assistive_tree","--test","dialogs"]

def prepare(pkg,oracle):
    path=pkg/"src/flight.rs"
    s=path.read_text()
    for name in ("acknowledge_delta","refuse_delta","take_delta","has_pending_revision",
                 "is_in_flight","seq","set_seed_eager_ack_for_test","set_seed_skip_encoder_reset_on_refuse_for_test"):
        s=s.replace("pub fn "+name+"(","fn original_"+name+"(")
    s=s.replace("generation: u32) -> bool {","generation: u32, log:&mut Observed) -> bool {")
    s=s.replace("original_take_delta(&mut self)","original_take_delta(&mut self, log:&mut Observed)")
    def sub(a,b):
        nonlocal s
        assert s.count(a)==1,a
        s=s.replace(a,b)
    def after(a,b):
        sub(a,a+"\n"+b)
    def record(n,status="0",detail="false"):
        return f"log.event(self,{n},{status},{detail});"
    after("let bytes = self.take_delta()?.to_vec();","emit(11, &self.delta_buf, &bytes);")
    after("Ok(Some(rev)) => {","log.id=[rev.header.session,rev.header.revision,rev.header.generation as u64,rev.header.whole as u64];"+record(20,1))
    sub("Ok(None) => break,","Ok(None) => {"+record(20)+"break},")
    after("Err(err) => {\n                        self.error = err;",record(20,2))
    after("if let Err(err) = self.snapshot.apply(&rev) {",record(21))
    after("let _ = self.engine.refuse(ack);\n                            self.invalidate_encoder_caches();",record(23)+record(24))
    marker="if !self.snapshot.entries().is_empty() {"
    sub(marker,record(21,1,"!self.snapshot.entries().is_empty()")+"\n"+marker)
    after("self.snapshot_back_guarded = self.engine.back_top_is_guarded();",record(25))
    after("self.snapshot_back_guarded = false;",record(26))
    after("let renewed = self.engine_mut().take_renewed_views();",record(27))
    after("let (_retired, changed) = self.dialogs.reconcile(&self.snapshot);",record(28,0,"changed"))
    after("self.sync_presented_dialogs_to_engine();",record(29))
    flush="self.flush_deferred_invokers(now_ms);"
    assert s.count(flush)==3
    parts=s.split(flush)
    s=parts[0]+"".join(flush+record(code)+part for part,code in zip(parts[1:],[40,36,30]))
    after("self.encode_delta(&rev, &renewed, force_whole);","log.event(self,31+force_whole as u64,0,false);")
    after("self.encode_whole_from_snapshot(hdr.revision, hdr.generation);",record(33))
    after("self.encode_dialog_tail_only(hdr.revision, hdr.generation);",record(34))
    after("let _ = self.engine.acknowledge(ack);",record(35))
    sub("Ok(cmds) => dialog_commands = cmds,","Ok(cmds) => {"+record(38,1,"!cmds.is_empty()")+"dialog_commands = cmds},")
    sub("Err(_) => return false,","Err(_) => {"+record(38)+"return false},")
    sub("} else if self.engine.acknowledge(ack) != Verdict::Accepted {\n                return false;\n            }",
        "} else { let ok=self.engine.acknowledge(ack)==Verdict::Accepted;"+record(37,"ok as u64")+"if !ok{return false;} }")
    after("let _ = self.apply_dialog_commands(&dialog_commands);",record(39))
    after("if !skip_reset {\n            self.invalidate_encoder_caches();",record(41))
    sub("if self.engine.refuse(ack) != Verdict::Accepted {","let ok=self.engine.refuse(ack)==Verdict::Accepted;"+record(42,"ok as u64")+"if !ok {")
    path.write_text(s+"\n"+(oracle/"loan.rs").read_text()+(oracle/"trace.rs").read_text()+(oracle/"generated.rs").read_text())
    extra(pkg,oracle)
    return TARGETS

def trace_counts(work):
    p=work/"trace.txt"
    rows=p.read_text().splitlines()
    unique=sorted(set(rows))
    p.write_text("\n".join(unique)+"\n")
    return dict(observed=len(rows),unique=len(unique))

def install(pkg,oracle):
    path=pkg/"src/flight.rs"
    s=path.read_text()
    header=s[:s.index("impl FlightState {")]
    clear=s[s.index("    pub(crate) fn invalidate_encoder_caches"):s.index("    /// Acknowledge the currently")]
    path.write_text(header+"impl Session {\n"+clear+"}\n"+(oracle/"loan.rs").read_text()+(oracle/"adapter/flight.rs").read_text())
    return {"ah_flight_copy":("0","exact_android","ah_flight_seed_storage"), "ah_flight_step":("0","flight_1247","one_in_flight_coalesces")}

CHANGES=[
    ("dst[i]=src[i]","dst[i]=0"),
    ("and s[1]==x[0]","and s[1]!=x[0]"),
    ("and s[3]==x[1]","and s[3]!=x[1]"),
    ("and s[4]==x[2]","and s[4]!=x[2]"),
    ("if s[11]==0: return 41","if s[11]!=0: return 41"),
    ("s[9]=1-s[11]","s[9]=s[11]"),
    ("if x[9]!=0: return 39","if x[9]==0: return 39"),
    ("if x[6]!=0: return 40","if x[6]==0: return 40"),
    ("s[7]+=1","s[7]+=2"),
    ("if s[12]>=2","if s[12]>=1"),
    ("if x[8]==3: return 22","if x[8]!=3: return 22"),
    ("if x[8]==0: return 23","if x[8]!=0: return 23"),
    ("if force: return 32","if force: return 31"),
    ("if op==36 and x[5]!=0","if op==36 or x[5]!=0"),
    ("if s[10]!=0: return 35","if s[10]==0: return 35"),
    ("if op==28 and x[9]!=0","if op==28 and x[9]==0"),
    ("if x[4]==0: return 0","if x[4]!=0: return 0"),
]

def extra(pkg,oracle):
    with (pkg/"src/flight.rs").open("a") as out:
        out.write((oracle/"boundaries.rs").read_text())

OP_BYPASSES={}
for op in (1,2,4,6,9,10,20,21,26,27,28,31,33,35,37):
    OP_BYPASSES[f"ah_flight_step@{op}"]=("0","flight_1247","one_in_flight_coalesces")
for op in (3,41,42):
    OP_BYPASSES[f"ah_flight_step@{op}"]=("0","flight_1247","refused_delta_resets")
for op in (5,7):
    OP_BYPASSES[f"ah_flight_step@{op}"]=("0","exact_android","ah_flight_seed_storage")
