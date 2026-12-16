TARGETS=["--lib","--test","custom_fonts","--test","tier2_text"]

def prepare(pkg,oracle):
    glyphs(pkg,oracle,False)
    with (pkg/"src/jni_measure.rs").open("a") as out:
        out.write("\n"+(oracle/"guards.rs").read_text())
    marshal(pkg,oracle)
    p=pkg/"src/measure.rs"
    s=p.read_text().replace("let now = self.clock.get().checked_add", """
        if std::thread::current().name().unwrap_or("").ends_with("ah_generated") || self.clock.get()<20 && std::thread::current().name().unwrap_or("").starts_with("measure::tests::"){
            trace_key(r,&key);
        }
        let now = self.clock.get().checked_add""")
    s=s.replace("let now = self.clock.get().checked_add","#[cfg(test)] let before = self.clock.get(); let now = self.clock.get().checked_add")
    s=s.replace("return *cached;", """#[cfg(test)] trace_call(r,before,true,*cached,self.cache.borrow().len(),now,self.last_hit.get());
            return *cached;""")
    s=s.replace("map.insert(owned, (metrics, Cell::new(now)));","""map.insert(owned, (metrics, Cell::new(now)));
        #[cfg(test)] trace_call(r,before,false,metrics,map.len(),now,self.last_hit.get());""")
    p.write_text(s+"\n"+(oracle/"keys.rs").read_text()+"\n"+(oracle/"cache_trace.rs").read_text())
    return TARGETS

def install(pkg,oracle):
    glyphs(pkg,oracle,True)
    p=pkg/"src/jni_measure.rs"
    s=p.read_text()
    p.write_text(s[:s.index("#[inline]")]+s[s.index("pub(crate) trait WakeOps"):s.index("/// Invoke `onAuthFenceWake")]+
                 s[s.index("pub(crate) trait VmAttachOps"):s.index("/// Run `f`")]+
                 (oracle/"adapter/jni.rs").read_text()+s[s.index("#[cfg(test)]"):])
    marshal(pkg,oracle)
    p=pkg/"src/measure.rs"
    s=p.read_text()
    s=s[:s.index("    fn measure_paragraph(")]+(oracle/"adapter/default.rs").read_text()+s[s.index("\n}\n\n/// Deterministic"):]
    p.write_text(s[:s.index("impl AndroidMeasure for FixedMeasure")]+
                 (oracle/"adapter/measure.rs").read_text()+s[s.index("#[cfg(test)]"):])
    for op in (1,2,3):
        FAULTS[f"ah_measure_continue@{op}"]=("0","exact_android","cache_distinguishes_text_style")
    return FAULTS

FAULTS={k:(v,"exact_android","jni_measure_guard_clears") for k,v in [
    ("ah_jni_step","0"),("ah_jni_fallback","false")]}
CHANGES=[("if op==18: return 19","if op==18: return 22"),
         ("if op==8: return 21","if op==8: return 20")]

def marshal(pkg,oracle):
    src=pkg/"src"
    (src/"ah_text_marshal.rs").write_text((oracle/"marshal.rs").read_text())
    with (src/"lib.rs").open("a") as out:
        out.write("\nmod ah_text_marshal;\n")

FAULTS.update({k:(v,"exact_android","cache_distinguishes_text_style") for k,v in [
    ("ah_measure_start","0"),("ah_measure_continue","0"),
    ("ah_measure_fixed","false"),("ah_measure_measure_paragraph","-2"),
    ("ah_measure_lookup","1"),("ah_measure_insert","0")]})
CHANGES.extend([
    ("if utf16 and code>0xffff:", "if false:"),
    ("if runs==1: row=7", "if false: row=7"),
    ("let n=table[2]", "let n=table[2]-1"),
    ("table[0]=1024", "table[0]=1025"),
])

def glyphs(pkg,oracle,adapter):
    p=pkg/"src/tier2_text.rs"
    s=p.read_text()
    if adapter:
        a=s.index("#[derive(Default)]\npub(crate) struct Tier2DeltaState {")
        s=s[:a]+"""pub(crate) struct Tier2DeltaState { cursor: [u32;2] }
impl Default for Tier2DeltaState {
    fn default() -> Self {
        let mut state = Self {cursor:[0;2]};
        state.reset();
        state
    }
}
impl Tier2DeltaState {
    pub(crate) fn reset(&mut self) {
        assert!(crate::ah_k::ah_face_reset(&mut self.cursor).unwrap());
    }
}

"""+s[s.index("trait Tier2SessionOps",a):]
        s=s.replace("self.env_revision.get().wrapping_add(1)",
                    "crate::ah_k::ah_tier2_text_invalidate_env(self.env_revision.get()).unwrap()")
        s=s[:s.index("fn register_plan_stacks")]+(oracle/"adapter/member.rs").read_text()+s[s.index("/// Install a session-local"):]
        s=s[:s.index("pub(crate) fn encode_glyph_lines_tail")]+(oracle/"adapter/tail.rs").read_text()+s[s.index("impl crate::Session"):]
    else:
        s=s.replace("pub(crate) fn encode_glyph_lines_tail","fn original_tail")
        s=member_trace(s)
        s+="\n"+(oracle/"glyph_capture.rs").read_text()
    loans=(oracle/"glyphs.rs").read_text()
    if adapter:
        loans=loans.replace("fn glyph_loans(","fn glyph_loans(start:usize,")
        loans=loans[:loans.index("    if let Some(ops)")]+"    visit_faces(engine,start,&mut add);\n"+loans[loans.index("    let wire ="):]
        s=s[:s.index("pub fn invalidate_env(")]+(oracle/"adapter/shaper.rs").read_text()+s[s.index("pub(crate) fn encode_glyph_lines_tail("):]
    p.write_text(s+"\n"+loans)

FLAGS="--cfg exact_tier2_text"
FEATURES=["--features","tier2-text"]
FAULTS["ah_face_reset"]=("false","tier2_text","tier2_apps_incremental")
FAULTS["ah_face_start"]=("u64::MAX","tier2_text","tier2_apps_incremental")
FAULTS["ah_face_commit"]=("false","tier2_text","tier2_apps_incremental")
FAULTS["ah_tier2_text_invalidate_env"]=("0","tier2_text","tier2_apps_incremental")
FAULTS["ah_tier2_text_encode_glyph_lines_tail"]=("0","tier2_text","tier2_apps_incremental")
FAULTS["ah_tier2_member"]=("0","custom_fonts","tier2_android_shaper")
CHANGES.extend([("if stack<8: return 0","if stack<=8: return 0"),
                ("if kind==2 and rows[pos+2]!=255:", "if kind==2:")])

def member_trace(s):
    s=s.replace("            match m.kind {", """
            let before=members.len();
            match m.kind {""")
    s=s.replace("        }\n        if !members.is_empty() {","""
            let mut x=(idx as u32).to_le_bytes().to_vec();
            x.push(match m.kind {K::Family=>0,K::UiSerif=>1,K::Serif=>2,K::UiMonospace=>3,K::Monospace=>4,_=>5});
            if let Some(fid)=m.family{x.extend(plan.str(plan.familie(fid).name).as_bytes());}
            let want=members.get(before).map_or("",String::as_str);
            crate::ah_trace::emit(7,&x,want.as_bytes());
        }
        if !members.is_empty() {""")
    return s.replace("self.env_revision.set(next);","""crate::ah_trace::emit(8,&self.env_revision.get().to_le_bytes(),&next.to_le_bytes());
        self.env_revision.set(next);""")

def trace_counts(work):
    from collections import Counter
    calls=Counter()
    hits=Counter()
    for line in (work/"cache.log").read_text().splitlines():
        case,_,hit,*_=line.split()
        calls[case]+=1
        hits[case]+=int(hit)
    assert calls and sum(hits.values())>0
    return dict(calls=calls,hits=hits)

# The private cache test fixtures allocate the full 4096-entry table.
WASM_TEST_FLAGS=["--wasm-ld-arg=-zstack-size=524288"]

FAULTS["ah_tier_request"]=("0","tier2_text","tier2_apps_incremental")
FAULTS["ah_tier_reply"]=("0","tier2_text","tier2_apps_incremental")


def extra(pkg,oracle):
    # The standalone adapter enables tier2-text. The joined default
    # feature set omits that Cargo dependency.
    import os
    from pathlib import Path
    import subprocess
    import sys
    out=Path(os.environ["TMPDIR"])/"text-provider"
    subprocess.run([sys.executable,oracle/"provider.py",out,pkg.parents[1]],check=True)
    os.environ["TA_ABI"]=str(out)


def provider_evidence(work):
    import json
    return json.loads((work/"text-provider/provider.json").read_text())
