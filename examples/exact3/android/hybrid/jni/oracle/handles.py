"""Extract the actual admission predicates, and replace all matching guards."""
import re

def expression(mode, values):
    return "crate::ah_k::ah_handle_dispatch("+",".join([values[0]+" as u64",str(mode),*[v+" as u64" for v in values[1:]],*["0"]*(4-len(values))])+").unwrap()"

def install(src):
    def guard(match):
        handle,cond=match.groups()
        if "flight_seq" in cond:
            assert cond==" || flight_seq <= 0 || revision < 0 || generation < 0"
            return "if !"+expression(1,[handle,"flight_seq","revision","generation"])+" {"
        if cond.endswith(" < 0"):
            return "if !"+expression(2,[handle,cond.split()[1]])+" {"
        refs=re.findall(r"(\w+)\.is_null\(\)",cond)
        if cond==" || token == 0":
            refs=["token"]
        assert not cond or refs,cond
        return "if !"+expression({0:0,1:3,2:4}[len(refs)],[handle,*refs])+" {"
    for name in ("jni.rs","jni/window.rs","jni/gestures.rs","jni/layout.rs","jni/tier2.rs"):
        p=src/name
        s=re.sub(r"if (handle|app_handle) == 0([^\n{]*) \{",guard,p.read_text())
        for h in ("handle","app_handle"):
            s=s.replace(f"if {h} != 0 {{","if "+expression(0,[h])+" {")
        if name=="jni/layout.rs":
            s=s.replace("if let Some(engine) = (handle as *mut Engine).as_mut() {",
                       "if "+expression(0,["handle"])+" { let engine=&mut *(handle as *mut Engine);")
            s=re.sub(r"let Some\(engine\) = \(handle as \*(mut|const) Engine\).as_(?:mut|ref)\(\) else \{\s*return 0;\s*\};",
                lambda m:"if !"+expression(0,["handle"])+" {return 0;} let engine=&"+("mut " if m[1]=="mut" else "")+"*(handle as *"+m[1]+" Engine);",s)
        p.write_text(s)

def tests(src,capture):
    if capture:
        j=(src/"jni.rs").read_text()
        clauses=[re.search(r"if (handle == 0"+suffix+r") \{",j)[1] for suffix in
                 ("",r" \|\| flight_seq[^\n{]+",r" \|\| wire_kind < 0",r" \|\| out_arr.is_null\(\)",r" \|\| name.is_null\(\) \|\| json.is_null\(\)")]
        body="match tag {"+",".join(f"{i}=>!({e})" for i,e in enumerate(clauses))+",_=>unreachable!()}"
    else:
        body="crate::ah_k::ah_handle_dispatch(handle as u64,tag,a as u64,b as u64,c as u64).unwrap()"
    return """
    #[test] fn ah_vm_handles(){
        for tag in 0..5u32 {
            for (handle,a,b,c) in [(0i64,1i64,1i64,1i32),(-1,1,1,1),(1,-1,1,1),(2,0,1,1),
                (1,1,0,0),(1,1,-1,0),(1,1,1,-1),(1,i32::MIN as i64,1,0)] {
                let (flight_seq,revision,generation,wire_kind)=(a,b,c,a as i32);
                let (out_arr,name,json)=(a as JObject,a as JObject,b as JObject);
                let passed="""+body+""";
                let x=[tag as u64,handle as u64,a as u64,b as u64,c as u64].into_iter().flat_map(u64::to_le_bytes).collect::<Vec<_>>();
                observe(26,&x,&[passed as u8]);
            }
        }
    }
    """
