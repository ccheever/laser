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
    p.write_text(s+"\n"+(oracle/"keys.rs").read_text())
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
    p.write_text(s[:s.index("impl AndroidMeasure for FixedMeasure")]+
                 (oracle/"adapter/measure.rs").read_text()+s[s.index("#[cfg(test)]"):])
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
        s=s.replace("self.env_revision.get().wrapping_add(1)",
                    "crate::ah_k::ah_tier2_text_invalidate_env(self.env_revision.get()).unwrap()")
        s=s[:s.index("fn register_plan_stacks")]+(oracle/"adapter/member.rs").read_text()+s[s.index("/// Install a session-local"):]
        s=s[:s.index("pub(crate) fn encode_glyph_lines_tail")]+(oracle/"adapter/tail.rs").read_text()+s[s.index("impl crate::Session"):]
    else:
        s=s.replace("pub(crate) fn encode_glyph_lines_tail","fn original_tail")
        s+="\n"+(oracle/"glyph_capture.rs").read_text()
    p.write_text(s+"\n"+(oracle/"glyphs.rs").read_text())

FLAGS="--cfg exact_tier2_text"
FEATURES=["--features","tier2-text"]
FAULTS["ah_tier2_text_invalidate_env"]=("0","tier2_text","tier2_apps_incremental")
FAULTS["ah_tier2_text_encode_glyph_lines_tail"]=("0","tier2_text","tier2_apps_incremental")
FAULTS["ah_tier2_member"]=("0","custom_fonts","tier2_android_shaper")
CHANGES.extend([("if stack<8: return 0","if stack<=8: return 0"),
                ("if kind==2 and rows[pos+2]!=255:", "if kind==2:")])
