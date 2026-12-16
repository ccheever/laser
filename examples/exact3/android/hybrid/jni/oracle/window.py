"""Connect the JNI constructors to the lead's registration and hook requests."""
def install(pkg,oracle):
    path=pkg/"src/window.rs"
    s=path.read_text()
    if "ah_app_begin(" in s:
        assert "ah_window_hook_begin(" in s
        return
    a=oracle/"adapter"
    start=s.index("        let plan = exact_plan::Plan::decode(")
    end=s.index("\n    }",start)
    s=s[:start]+(a/"registration.rs").read_text()+s[end:]
    assert s.count("kept.filter(|_| is_primary && !rooted)")==2
    s=s.replace("kept.filter(|_| is_primary && !rooted)","kept")
    s=s.replace("        before_open: impl FnOnce", "        kind:u32,\n        before_open: impl FnOnce")
    s=s.replace("            |_| Ok(()),","            1, |_| Ok(()),",1)
    for tag in (2,3):
        s=s.replace("            wake,\n            move |engine| {",f"            wake,\n            {tag}, move |engine| {{",1)
    s=s.replace("        let mut engine = crate::core_engine::boot_in_app(", """        // AndroidApp carries only the published Arc (phase 3).
        let registration=crate::ah_k::ah_app_register(3).unwrap();
        assert_eq!(registration,4);
        let boot = crate::core_engine::boot_in_app(""",1)
    old='        .map_err(|r| format!("the session refused the plan: {r}"))?;\n        before_open(&mut engine)?;'
    assert old in s
    s=s.replace(old,'''        .map_err(|r| ah_jni_detail::plan(false,&r));
'''+(a/"hook.rs").read_text(),1)
    # Window can be built without the test-only JNI module on a host.
    common=(a/"convert.rs").read_text()
    chunks=common[common.index("fn chunks("):common.index("pub(crate) fn units(")]
    plan=common[common.index("pub(crate) fn plan("):common.index("pub(crate) fn notice(")]
    path.write_text(s+"\nmod ah_jni_detail {use crate::ah_k as k;\n"+chunks+plan+"}\n")
