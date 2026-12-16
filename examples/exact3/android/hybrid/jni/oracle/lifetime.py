def patch(pkg,oracle):
    a=oracle/"adapter"
    p=pkg/"src/jni.rs"
    j=p.read_text()
    def body(s,fn,code):
        start=s.index("{",s.index(fn))+1
        end=s.index("\n    }",start)
        return s[:start]+"\n"+code+s[end:]
    j=body(j,"fn attach(vm:",(a/"env.rs").read_text())
    j=j.replace("attached_by_guard: bool","lease: u32").replace("if self.attached_by_guard {","if crate::ah_k::ah_vm_release(self.lease).unwrap() {")
    j=body(j,"fn new(env: JNIEnv, measurer:",(a/"measure.rs").read_text())
    start=j.index("            let runs = if !cfg!")
    end=j.index("\n        }",start)
    j=j[:start]+(a/"paragraph.rs").read_text()+j[end:]
    drop=j.index("impl Drop for JniMeasure")
    j=j[:drop]+body(j[drop:],"fn drop(", """
        unsafe {
            if let Some(guard)=ScopedEnv::attach(self.vm) {
                let mut op=crate::ah_k::ah_jm_begin(2,false,false).unwrap();
                while op!=14 {
                    match op {
                        12=>delete_global_ref(guard.raw(),self.measurer),
                        13=>delete_global_ref(guard.raw(),self.out_arr),
                        _=>unreachable!()
                    }
                    op=crate::ah_k::ah_jm_complete(op,false,true).unwrap();
                }
            }
        }
    """)
    p.write_text(j)
    p=pkg/"src/jni/window.rs"
    w=body(p.read_text(),"fn new(env: JNIEnv, wake_obj:",(a/"wake.rs").read_text())
    for action,code in [("false",11),("true",12)]:
        w=w.replace("if let Some(guard) = ScopedEnv::attach(self.vm) {",f"""
            let guard=ScopedEnv::attach(self.vm);
            if crate::ah_k::ah_waker_use({action},guard.is_some() as u32).unwrap()=={code} {{
                let guard=guard.unwrap();""",1)
    p.write_text(w)
