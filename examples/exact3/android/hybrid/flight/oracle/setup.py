TARGETS=["--lib","--test","flight_probes","--test","flight_1247","--test","defect_inactive_route_paint_through","--test","defect_assistive_tree","--test","dialogs"]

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
    # Record the actual cfg-selected callback order, even for empty banks.
    # The million-row comparison does not log reset calls to disk.
    fields=("sent_nodes","sent_children","sent_inert","sent_entry_nodes","cover_roots",
            "prev_quiet","gesture_nodes","prev_gesture_styles","tier2_delta","live_videos",
            "live_vectors","live_transforms","dialogs","sent_scopes","dynamic_colours",
            "live_native_views","live_native_view_flags")
    after("fn invalidate_encoder_caches(&mut self) {","let mut resets = Vec::<u8>::new();")
    for tag,field in enumerate(fields,1):
        at=s.index("self."+field, s.index("fn invalidate_encoder_caches"))
        stop=s.index(";",at)
        # A cfg attribute guards the whole observed operation.
        s=s[:at]+"{"+s[at:stop+1]+f"resets.push({tag});"+"}"+s[stop+1:]
    cfgs=('all(feature="tier2-text",exact_tier2_text)', "all(exact_native,exact_video)", "exact_vectors",
          "all(exact_native,exact_transforms)", "all(exact_native,exact_dialogs)", "all(exact_native,exact_scene_admission)",
          "exact_dynamic_colours", "all(exact_native,exact_native_views)")
    caps=" | ".join(f"((cfg!({cfg}) as u8)<<{i})" for i,cfg in enumerate(cfgs))
    sub("    }\n\n    /// Acknowledge the currently", '    if std::thread::current().name()!=Some("ah_native::ah_generated") { emit(12, &['+caps+'], &resets); }\n    }\n\n    /// Acknowledge the currently')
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
    loan=(oracle/"loan.rs").read_text().split("impl Session {")[0]
    lib=pkg/"src/lib.rs"
    body=lib.read_text()
    template=(oracle/"adapter/caches.rs").read_text()+(oracle/"adapter/flight.rs").read_text()
    if "roots: delta::Roots," in body:
        # The directory is private to delta. Expose its immutable loan
        # inside the disposable module, without copying or repacking it.
        with (pkg/"src/delta.rs").open("a") as out:
            out.write("""
impl Roots {
    pub(crate) fn flight_loan(&self) -> (&[u32], u32) {
        (&self.0.dir, self.0.words.len().try_into().unwrap())
    }
}
""")
        # Parent navigation.install_visits binds both operations after
        # all participating modules have been installed.
    else:
        assert "roots: Vec<u32>," in body
        template=template.replace("let (dir, space) = self.roots.flight_loan();",
                                  """let space=self.roots.len().try_into().unwrap_or(u32::MAX);
        let dir=&[1,0,space];""")
        template=template.replace("self.snapshot_back_popped = self.engine.back_popped_visits();",
                                  "self.publish_visits(&self.engine.back_popped_visits());")
        template=template.replace("self.snapshot_back_popped.clear();","self.publish_visits(&[]);")
        template+="\n"+(oracle/"standalone.rs").read_text()
    if "pub(crate) fn reset(&mut self)" not in (pkg/"src/tier2_text.rs").read_text():
        template=template.replace("self.tier2_delta.reset()", "self.tier2_delta = Default::default()")
    path.write_text(header+loan+template)
    for name in ("next_flight_seq","need_whole_delta","seed_eager_ack","seed_skip_encoder_reset_on_refuse"):
        body="".join(line for line in body.splitlines(keepends=True)
                     if not line.strip().startswith((name+":", "pub(crate) "+name+":")))
    body=body.replace("flight: FlightState,", "flight: [u64; 18],").replace("flight: FlightState::Idle,", "flight: [0; 18],")
    assert body.count("flight: [")==2
    lib.write_text(body)
    return entries()

def entries():
    main=("flight_1247","one_in_flight_coalesces")
    return {
        "ah_flight_copy":("0","exact_android","ah_flight_seed_storage"),
        "ah_flight_step":("0",*main),
        "ah_flight_drive":("0",*main),
        "ah_flight_state":("false",*main),
        "ah_flight_roots":("false",*main),
        "ah_flight_revision":("0",*main),
        "ah_popped_publish":("u64::MAX",*main),
        "ah_flight_invalidate_encoder_caches":("0","flight_1247","refused_delta_resets")
    }

CHANGES=[
    ("s[14]!=ticket", "s[14]==ticket"),
    ("s[15]!=session", "s[15]==session"),
    ("s[16]!=as_u64(generation)", "s[16]==as_u64(generation)"),
    ("if action==1 and s[17]==1", "if action==1 and s[17]==2"),
    ("if s[17]==2: action=1", "if s[17]==2: action=0"),
    ("if action==44: s[12]=as_u64(op)","if action==44: s[12]=31"),
    ("dst[2]=h.session", "dst[2]=h.revision"),
    ("if inks[i]!=0: return 3", "if inks[i]==0: return 3"),
    ("if (features&128)!=0:", "if (features&128)==0:"),
    ("requests[n]=as_u8(9+i)", "requests[n]=as_u8(8+i)"),
    ("if request==15: return ah_accent_reset", "if request==13: return ah_accent_reset"),
    ("and as_u32(span)!=0", "and as_u32(span)==0"),
    ("dst[i]=src[i]","dst[i]=0"),
    ("and s[1]==x[0]","and s[1]!=x[0]"),
    ("and s[3]==x[1]","and s[3]!=x[1]"),
    ("and s[4]==x[2]","and s[4]!=x[2]"),
    ("if s[11]==0: return 41","if s[11]!=0: return 41"),
    ("s[9]=1-s[11]","s[9]=s[11]"),
    ("if x[9]!=0: return 39","if x[9]==0: return 39"),
    ("if x[6]!=0: return 40","if x[6]==0: return 40"),
    ("s[7]=s[7]+%1","s[7]=s[7]+%2"),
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
    journeys(pkg,oracle)
    path=pkg/"src/flight.rs"
    if "fn run_flight(" in path.read_text():
        import runpy
        probe=runpy.run_path(str(oracle/"answers.py"))
        path.write_text(probe["instrument"](path.read_text(),entries()))
    with path.open("a") as out:
        tests=(oracle/"boundaries.rs").read_text()
        if "fn run_flight(" in (pkg/"src/flight.rs").read_text():
            tests=tests.replace("assert!(!first.is_empty());", """
    assert!(first.len()>7);
    assert_eq!(first.as_slice(),session.delta_buf.as_slice());
    let visits = [u64::MAX,1,1,2,4,0,8,2,6,7,9,3,11,8,15];
    session.publish_visits(&visits);
    assert_eq!(session.snapshot_back_popped,visits);
    session.publish_visits(&[]);
    assert!(session.snapshot_back_popped.is_empty());""")
            tests=tests.replace("session.next_flight_seq", "session.flight[7]")
            tests=tests.replace("session.seed_skip_encoder_reset_on_refuse", "(session.flight[11] != 0)")
        out.write(tests)

OP_BYPASSES={}
for op in (1,2,6,20,21,26,27,28,31,33,35,37):
    OP_BYPASSES[f"ah_flight_drive@{op}"]=("0","flight_1247","one_in_flight_coalesces")
for op in (4,9,10):
    OP_BYPASSES[f"ah_flight_step@{op}"]=("0","flight_1247","one_in_flight_coalesces")
for op in (3,32,41,42):
    OP_BYPASSES[f"ah_flight_drive@{op}"]=("0","flight_1247","refused_delta_resets")
for op in (5,7,8,43):
    OP_BYPASSES[f"ah_flight_drive@{op}"]=("0","exact_android","ah_flight_seed_storage")
OP_BYPASSES["ah_flight_drive@44"]=("0","exact_android","ah_flight_sequence_limit")
OP_BYPASSES["ah_flight_drive@25"]=("0","flight_probes","paint_publications")

def journeys(pkg, oracle):
    body = (oracle/"journeys.rs").read_text()
    for name, const in (("assistive_tree", "AX_PROBE_APP"), ("inactive_route_paint_through", "PAINT_PROBE_APP")):
        source = (pkg/"tests"/("defect_"+name+".rs")).read_text()
        start = source.index("const "+const+":")
        body += "\n" + source[start:source.index('"##;', start)+4] + "\n"
    (pkg/"tests/flight_probes.rs").write_text(body)


def provider_evidence(work):
    import runpy
    from pathlib import Path
    probe=runpy.run_path(str(Path(__file__).with_name("answers.py")))
    return probe["challenge"](work,entries())
