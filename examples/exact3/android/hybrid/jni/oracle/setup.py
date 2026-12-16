import os
TARGETS = ["--lib","ah_"] if os.getenv("AH_JNI_QUICK") else ["--tests", "--no-fail-fast"]
WASM_TEST_FLAGS=["--wasm-ld-arg=-zstack-size=524288"]

def enable(pkg):
    lib=pkg/"src/lib.rs"
    src=lib.read_text().replace('#[cfg(target_os = "android")]\nmod jni;', '#[cfg(any(test,target_os = "android"))]\nmod jni;')
    src=src.replace('#[cfg(all(target_os = "android", feature = "clipboard-writer"))]', '#[cfg(any(test,all(target_os = "android",feature = "clipboard-writer")))]')
    lib.write_text(src)
    j=pkg/"src/jni.rs"
    j.write_text(j.read_text().replace('#[cfg(feature = "clipboard-writer")]', '#[cfg(any(test,feature = "clipboard-writer"))]').replace("#[cfg(exact_core_product)]","#[cfg(any(test,exact_core_product))]").replace("#[cfg(exact_layout_motion)]","#[cfg(any(test,exact_layout_motion))]"))
    win=pkg/"src/jni/window.rs"
    win.write_text(win.read_text().replace("#![cfg(exact_core_product)]","#![cfg(any(test,exact_core_product))]"))

    j.write_text(j.read_text().replace('#[cfg(all(feature = "tier2-text", exact_tier2_text))]\npub(crate) mod tier2;', '#[cfg(any(test, all(feature = "tier2-text", exact_tier2_text)))]\npub(crate) mod tier2;'))
    tier=pkg/"src/jni/tier2.rs"
    tier.write_text(tier.read_text().replace('#[no_mangle]', '#[cfg(all(feature = "tier2-text", exact_tier2_text))]\n#[no_mangle]'))

def extra(pkg,oracle):
    window=pkg/"src/window.rs"
    tag="kind," if "kind:u32,\n        before_open" in window.read_text() else ""
    with window.open("a") as out:
        out.write("\n"+(oracle/"hook-test.rs").read_text().replace("/*kind*/",tag))
    with (pkg/"src/gestures.rs").open("a") as out:
        out.write("\n"+(oracle/"enqueue.rs").read_text())
    import runpy
    lookup=runpy.run_path(str(oracle/"handles.py"))["tests"](pkg/"src","original_units" in (pkg/"src/jni.rs").read_text())
    lookup+=(oracle/"lookup.rs").read_text()
    fixture=cut((pkg/"tests/deadlines.rs").read_text(),"const STATIC_APP","const PARTIAL_FAIL")
    lookup+=(oracle/"projection.rs").read_text()
    lookup+=(oracle/"launch.rs").read_text()
    lookup+=(oracle/"layout.rs").read_text()
    lookup+=(oracle/"lease.rs").read_text()
    with (pkg/"src/jni/window.rs").open("a") as w:
        w.write("""
        #[cfg(test)]
        pub(super) unsafe fn probe_wake(env:JNIEnv,obj:JObject) {
            if let Some(w)=JniWakeBox::new(env,obj) {w.wake();}
        }
        """)
    lookup+=(oracle/"regions.rs").read_text()
    lookup+=(oracle/"bytes.rs").read_text()
    lookup+=(oracle/"text.rs").read_text()
    lookup+=runpy.run_path(str(oracle/"policy.py"))["tests"](pkg/"src","original_units" in (pkg/"src/jni.rs").read_text())
    lookup+=fixture+(oracle/"host.rs").read_text()
    if "original_units" in (pkg/"src/jni.rs").read_text():
        lookup=lookup.replace("// TRACE","crate::ah_trace::emit(tag,x,y);")
    else:
        lookup=lookup.replace("// TRACE", """
        fn hex(b:&[u8])->String {if b.is_empty(){return "-".into()} b.iter().map(|v|format!("{v:02x}")).collect()}
        let expected=format!("{} {} {}",tag,hex(x),hex(y));
        assert!(include_str!("ah_vectors.txt").lines().any(|l|l==expected),"{expected}");
        """)
        (pkg/"src/ah_vectors.txt").write_bytes((oracle/"vectors.txt").read_bytes())
    with (pkg/"tests/defect_ime_composition.rs").open("a") as out:
        out.write("\n#[test] fn ah_ime_host(){check_field_host_ime_contracts(&repo_root());}\n")
    with (pkg/"src/jni.rs").open("a") as out:
        out.write("\n#[cfg(test)] mod calls {\n"+(oracle/"calls.rs").read_text()+lookup+"\n}\n")

def cut(s,a,b):
    start=s.index(a)
    return s[start:s.index(b,start)]

def replace(s,before,after):
    assert before in s,before
    return s.replace(before,after)

def reference(j,g,w,l,t):
    # Move the original expressions unchanged to a callable boundary.
    # Supply the same scalar operands the platform call received.
    clamp=cut(j,"now_ms.max(0) as u64",",")
    hinge=cut(w,"hinge_x_dp.max(0) as u32",",")
    bits=cut(g,"u32::from(avail.can_move_up)",";")
    clock=cut(l,"now.max(engine.now())",").is_ok()")
    curve=cut(l,"curve < 0"," {")
    sdk=cut(t,"if failed || sdk <= 0","\n}")
    active=cut(l,"!engine.is_active(id as u64, Property::Layout)"," {")
    count=cut(l,"length(env, out) != 4"," {")
    return """
    struct Move{can_move_up:bool,can_move_down:bool}
    struct Clock(u64);
    impl Clock{ fn now(&self)->f64{ f64::from_bits(self.0) } }
    pub fn original_select(op:u32,a:u64,b:u64)->u64{
        match op{
            1=>{let now_ms=a as i64; """+clamp+"""},
            2=>{let hinge_x_dp=a as i32; u64::from("""+hinge+""")},
            3=>{let avail=Move{can_move_up:a!=0,can_move_down:b!=0};u64::from("""+bits+""")},
            4=>{let engine=Clock(b);let now=f64::from_bits(a);("""+clock+""").to_bits()},
            5=>{let curve=a as i32;if """+curve+"""{0}else{1}},
            6=>{let failed=b!=0;let sdk=a as i32;("""+sdk+""") as u64},
            7=>{let active=a!=0;let length=|_:(),_:()|b as i32;
                let env=();let out=();if """+active.replace("engine.is_active(id as u64, Property::Layout)","active").replace("out.is_null()","false")+"""{return 0;}
                if """+count+"""{return 0;} 1},
            _=>unreachable!()
        }
    }
    """

def patch(pkg,oracle,capture):
    src=pkg/"src"
    paths=[src/name for name in ("jni.rs","jni/raw.rs","jni/gestures.rs","jni/window.rs","jni/layout.rs","jni/tier2.rs")]
    j,r,g,w,l,t=[p.read_text() for p in paths]
    units=cut(j,"let units: Vec<u16> =","\n    let Ok(len)")
    safe=cut(r,"let safe: String =","\n    let text = CString")
    frame=cut(j,"let mut frame = Vec::with_capacity(4 + aborted.len()", "    new_byte_array(env, &frame)")
    flat=cut(w,"let mut flat = Vec::with_capacity(intents.len()", "    new_string_array(env, &flat)")
    if capture:
        helper=(oracle/"trace.rs").read_text()+reference(j,g,w,l,t)
        formats=[cut(src,'format!("'+name,');') for src,name in [
            (j,"jni.string-overflow"),(j,"jni.array-overflow"),(r,"jni.array-overflow"),
            (r,"{label}.null")]]
        formats.append(cut(r,'format!("{label}.length','),')+')')
        helper+="""
        pub fn notice(tag:u32,label:&str,n:usize,len:i32)->String {
            struct Size(usize);
            impl Size { fn len(&self)->usize {self.0} }
            let (units,items,data,N)=(Size(n),Size(n),Size(n),n);
            match tag {"""+",".join(str(i+1)+"=>"+fmt.rstrip().rstrip(",") for i,fmt in enumerate(formats))+",_=>unreachable!()}}"
        helper+="pub fn original_units(s:&str)->Vec<u16>{"+units+"units}\n"
        helper+="pub fn original_safe(message:&str)->String{"+safe+"safe}\n"
        helper+="pub fn original_frame(aborted:Vec<u64>)->Vec<u8>{"+frame+"frame}\n"
        helper+="pub fn original_intents(intents:Vec<WindowIntent>)->Vec<String>{"+flat+"flat}\n"
    else:
        helper=(oracle/"adapter/convert.rs").read_text()
    # Expose the two stock hit projections and the untouched expressions to the fixture.
    hits=cut(g,"    let mut hit_u64 =", "    session.step_pointer(")
    commit=cut(g,"        flat.push(c.node", "    }\n    new_string_array")
    action=cut(g,"        flat.push(lid", "    }\n    new_string_array")
    if capture:
        g+="\npub(super) unsafe fn jni_hits(env:JNIEnv,hit_nodes:JLongArray)->Vec<u64>{"+hits+"hit_u64}\n"
        helper+="pub(crate) fn commit(flat:&mut Vec<String>,c:exact_motion::gesture::GestureCommit){"+commit+"}\n"
        helper+="pub(crate) fn append_fields(flat:&mut Vec<String>,_:bool,lid:u64,_:u64,id:String){"+action+"}\n"
    else:
        g=replace(g,hits,"    let hit_u64=jni_hits(env,hit_nodes);\n")
        g=replace(g,cut(g,"    let mut hit: Vec<u64>", "    let session ="), "    let hit=jni_hits(env,hit_nodes);\n")
        for key in ("codes","commits"):
            g=replace(g,"if "+key+".is_empty() {","if !crate::ah_k::ah_jni_publish(false,true,"+key+".len() as u64).unwrap() {")
        g+="\n"+(oracle/"adapter/hit.rs").read_text()
    app=cut(w,'format!("the app refused', ');')
    session=cut(j,'format!("the session refused', ');')
    if capture:
        helper+="pub fn plan(app:bool,refusal:&str)->String{if app{"+app+"}else{"+session+"}}"
    else:
        w=replace(w,app,'super::vm::plan(true,&refusal)')
        w=replace(w,'&refusal.to_string()', '&refusal')
        j=replace(j,session,'vm::plan(false,&refusal)')
    if capture:
        rect=cut(l,"[v.x, v.y, v.z, v.w]",".as_ptr()")
        helper+="pub fn rectangle(v: exact_motion::Value)->[f64;4]{"+rect+"}"
        pair=cut(j,"let pair = [scheduled.delay_ms", ";")
        token=cut(j,"scheduled.token as JLong","\n}")
        helper+="pub fn schedule(token:u64,at_ms:f64,delay_ms:f64)->(i64,[f64;2]){use super::JLong;let scheduled=crate::ScheduledDeadline{token,at_ms,delay_ms};"+pair+";("+token+",pair)}"
    else:
        j=replace(j,"    match session.take_delta() {\n        Some(bytes) => new_byte_array(env, bytes),\n        None => ptr::null_mut(),\n    }","""
    let bytes=session.take_delta();
    if crate::ah_k::ah_jni_publish(true,bytes.is_some(),0).unwrap() {
        new_byte_array(env,bytes.unwrap())
    } else {ptr::null_mut()}""")
        for key in ("reqs","aborted","bytes"):
            before="if "+key+".is_empty() {"
            assert j.count(before)==(2 if key=="reqs" else 1), key
            j=replace(j,before,"if !crate::ah_k::ah_jni_publish(false,true,"+key+".len() as u64).unwrap() {")
        j=replace(j,"    if !out_arr.is_null() {\n        let pair = [scheduled.delay_ms, scheduled.at_ms];","""    let (token,pair)=vm::schedule(scheduled.token,scheduled.at_ms,scheduled.delay_ms);
    if !out_arr.is_null() {""")
        j=replace(j,"scheduled.token as JLong","token")
    j=replace(j,units,"let units=vm::units(s);")
    j=replace(j,frame,"let frame=vm::frame(aborted);\n")
    r=replace(r,safe,"let safe=super::vm::safe(message);")
    w=replace(w,flat,"let flat=super::vm::intents(intents);\n")
    for x in ("hinge_x_dp","hinge_w_dp","hinge_y_dp","hinge_h_dp"):
        w=replace(w,x+".max(0) as u32","super::vm::select(2,"+x+" as u32 as u64,0) as u32")
    for x in ("c.node","c.wire_id()","bits","lid"):
        g=replace(g,x+".to_string()","super::vm::decimal("+x+" as u64)")
    g=replace(g,cut(g,"u32::from(avail.can_move_up)",";"),"super::vm::select(3,avail.can_move_up as u64,avail.can_move_down as u64)")
    if not capture:
        g=replace(g,cut(g,"        flat.push(super::vm::decimal(c.node", "    }\n    new_string_array"),"        super::vm::commit(&mut flat,c);\n")
        g=replace(g,cut(g,"        flat.push(super::vm::decimal(lid", "    }\n    new_string_array"),"        super::vm::append_fields(&mut flat,true,lid as u64,0,id);\n")
    j=replace(j,"loader_now_ms.max(0) as u64","vm::select(1,loader_now_ms as u64,0)")
    j=replace(j,"now_ms.max(0) as u64","vm::select(1,now_ms as u64,0)")
    w=replace(w,"now_ms.max(0) as u64","super::vm::select(1,now_ms as u64,0)")
    if not capture:
        l=replace(l,"now.max(engine.now())","f64::from_bits(super::vm::select(4,now.to_bits(),engine.now().to_bits()))")
        l=replace(l,cut(l,"    let timing = if curve < 0", "\n}"),(oracle/"adapter/observe.rs").read_text())
        l=replace(l,cut(l,"    if !engine.is_active", "\n}"),(oracle/"adapter/sample.rs").read_text())
    t=replace(t,cut(t,"if failed || sdk <= 0","\n}"),"super::vm::select(6,sdk as u32 as u64,failed as u64) as i32")
    if not capture:
        t=replace(t,cut(t,"/// Read the session-owned", "#[cfg(all(feature"),(oracle/"adapter/lookup.rs").read_text())
    j+="\npub(crate) mod vm {\n"+helper+"\n}\n"
    for p,s in zip(paths,[j,r,g,w,l,t]):
        p.write_text(s)

def prepare(pkg,oracle):
    from pathlib import Path
    import os
    import subprocess
    work=Path(os.environ["TMPDIR"])
    subprocess.run(["rustc","-O",oracle/"maximum.rs","-o",work/"maximum"],check=True)
    zeros=subprocess.check_output([work/"maximum"])
    assert len(zeros.splitlines())==4
    (work/"maximum.txt").write_bytes(zeros)
    copy=(oracle/"adapter/convert.rs").read_text().replace("use crate::ah_k as k;","")
    Path(os.environ["TMPDIR"],"convert.rs").write_text(copy)
    enable(pkg)
    patch(pkg,oracle,True)
    extra(pkg,oracle)
    return TARGETS

def trace_counts(work):
    import re, shutil
    binary, = re.findall(r"Running unittests src/lib.rs \((.+)\)", (work/"capture.log").read_text())
    shutil.copy2(binary,work/"original-tests")
    p=work/"trace.txt"
    rows=p.read_text().splitlines()
    import platform
    from pathlib import Path
    host="arm" if platform.machine() in ("aarch64","arm64") else "x86"
    prior="x86" if host=="arm" else "arm"
    def read(name):
        return (Path(__file__).parent/f"max-{name}.txt").read_text().splitlines()
    assert set(read(host))=={r for r in rows if r.startswith(("14 ","18 "))}
    unique=sorted(set(rows+read(prior)))
    p.write_text("\n".join(unique)+"\n")
    return dict(observed=len(rows),unique=len(set(rows)),cross_target=len(read(prior)))

def install(pkg,oracle):
    enable(pkg)
    patch(pkg,oracle,False)
    p=pkg/"src/jni.rs"
    j=p.read_text()
    p.write_text(replace(j,cut(j,"unsafe fn new_jstring","/// Scoped JNI"),(oracle/"adapter/text.rs").read_text()))
    install_effects(pkg,oracle)
    import runpy
    runpy.run_path(str(oracle/"handles.py"))["install"](pkg/"src")
    runpy.run_path(str(oracle/"lifetime.py"))["patch"](pkg,oracle)
    runpy.run_path(str(oracle/"policy.py"))["patch"](pkg/"src")
    p=pkg/"src/jni/window.rs"
    w=p.read_text()
    p.write_text(replace(w,cut(w,"    let Some(url) = try_read_jstring(env, initial_url)", "    let viewport ="),(oracle/"adapter/launch.rs").read_text()))
    runpy.run_path(str(oracle/"window.py"))["install"](pkg,oracle)
    lifetime={name:("false" if name in ("ah_vm_release","ah_jm_admit") else "0","exact_android","ah_vm_lease")
              for name in ("ah_vm_query","ah_vm_complete","ah_vm_release","ah_jm_begin","ah_jm_complete","ah_jm_admit","ah_waker_begin","ah_waker_next","ah_waker_use")}
    return {**lifetime,
        "ah_jni_launch":("0","exact_android","ah_vm_launch"),
        "ah_jni_plan":("0","exact_android","ah_vm_launch"),
        "ah_jni_notice":("0","exact_android","ah_vm_palette"),
        "ah_jni_copy":("false","exact_android","ah_vm_bytes"),
        "ah_jni_throw":("0","exact_android","ah_vm_strings"),
        **{name:("0","exact_android","ah_vm_registration") for name in
           ("ah_app_begin","ah_app_register","ah_app_reply","ah_window_hook_begin","ah_window_hook_complete")},
        "ah_jni_schedule":("0","exact_android","ah_vm_schedule"),
        "ah_jni_publish":("false","exact_android","ah_vm_"),
        "ah_jni_rectangle":("0","exact_android","ah_vm_layout"),
        "ah_jni_observe":("0","exact_android","ah_vm_layout"),
        "ah_jni_sample":("0","exact_android","ah_vm_layout"),
        "ah_jni_columns":("0","exact_android","ah_vm_projection"),
        "ah_jni_hits":("0","exact_android","ah_vm_projection"),
        "motion_gesture_commit_format_payload":("NumWrite{end:0,left:0,needed:0,status:0}","exact_android","ah_vm_projection"),
        "motion_gesture_commit_wire_id":("0","exact_android","ah_vm_projection"),
        "ah_jni_prefix":("0","exact_android","ah_vm_text"),
        "ah_fields_decode_utf16_strict":("-2","exact_android","ah_vm_text"),
        "ah_jni_bytes_begin":("2","exact_android","ah_vm_bytes"),
        "ah_jni_bytes_reserve":("2","exact_android","ah_vm_bytes"),
        "ah_jni_bytes_reply":("2","exact_android","ah_vm_bytes"),
        "ah_jni_boot":("0","exact_android","ah_vm_routes"),
        "ah_jni_route":("0","exact_android","ah_vm_routes"),
        "ah_jni_region":("0","exact_android","ah_vm_routes"),
        "ah_jni_clipboard":("0","exact_android","ah_vm_clipboard"),
        "ah_jni_palette":("0","exact_android","ah_vm_palette"),
        "ah_transfer_start":("0","exact_android","ah_vm_palette"),
        "ah_transfer_complete":("0","exact_android","ah_vm_palette"),
        "ah_handle_dispatch":("false","exact_android","ah_vm_handles"),
        "ah_jni_lookup":("0","exact_android","ah_vm_lookup"),
        "ah_jni_string":("0","exact_android","ah_vm_strings"),
        "ah_jni_decimal":("0","exact_android","ah_vm_numbers"),
        "ah_jni_select":("0","exact_android","ah_vm_policy"),
        "ah_jni_aborted":("0","exact_android","ah_vm_numbers"),
        "ah_jni_window_intent":("0","exact_android","ah_vm_numbers"),
    }

OP_BYPASSES={"ah_jm_complete@16":("0","exact_android","ah_vm_paragraph"),
             "ah_jni_string@2":("0","exact_android","ah_vm_strings")}
# Test real exception, read and release paths independently of the first call.
for name in ("ah_transfer_start@3","ah_transfer_complete@7","ah_transfer_complete@11",
             "ah_transfer_complete@12","ah_jni_notice@4","ah_jni_notice@5"):
    OP_BYPASSES[name]=("0","exact_android","ah_vm_palette")
OP_BYPASSES["ah_jni_throw@2"]=("0","exact_android","ah_vm_strings")
OP_BYPASSES["ah_jni_observe@1"]=("0","exact_android","ah_vm_layout")
for step in (2,3):
    OP_BYPASSES["ah_jni_sample@"+str(step)]=("0","exact_android","ah_vm_layout")
for op in range(1,8):
    OP_BYPASSES["ah_jni_select@"+str(op)]=("0","exact_android","ah_vm_policy")

import platform
if platform.machine() in ("aarch64","arm64"):
    OP_BYPASSES["ah_jni_select@8"]=OP_BYPASSES.pop("ah_jni_select@4")

CHANGES=[
    ("if required and ibc==0: return 8","if required and ibc==0: return 0"),
    ("if kind==4 and index==1: return 9","if kind==4 and index==1: return 8"),
    ("if op==3: return as_u32(bits&65535)","if op==3: return as_u32(bits&65534)"),
    ("q.ticket==c.ticket","q.ticket!=c.ticket"),
    ("slot[4]!=0 and next!=10","slot[4]!=0 and next!=11"),
    ("if space<loan[2]: return 1","if space<=loan[2]: return 1"),
    ("if result==0: return 22","if result==0: return 0"),
    ("if result!=0: return 23","if result!=0: return 0"),
    ("if not present: return 4","if not present: return 1"),
    ("if x>0xdbff or pos==units.len: return -2","if x>0xdbff or pos==units.len: return 0"),
    ("AhEnvAction.Own: return true","AhEnvAction.Own: return false"),
    ("if ok: s.op=8","if ok: s.op=0"),
    ("if yes: s.op=5","if yes: s.op=0"),
    ("return a!=0 and a<0x8000000000000000","return a<0x8000000000000000"),
    ("if value==0: return 6","if value==0: return 1"),
    ("if result<0: return 4","if result<0: return 1"),
    ("if s.size!=s.expected: return 5","if s.size!=s.expected: return 0"),
    ("return a&b","return a|b"),
    ("if step==5: return 6","if step==5: return 0"),
    ("n>dst.len or ids.len>(dst.len-n)/8","n>dst.len or ids.len>=(dst.len-n)/8"),
    ("v:as_u32(total&0xffffffff)","v:as_u32(total&0xfffffffe)"),
    ("as_u32(ids[i]>>32)","as_u32(ids[i]>>33)"),
    ("if target: dst[7]=2","if not target: dst[7]=2"),
    ("if flag: dst[5]=49","if flag: dst[5]=50"),
    ('let name=b"close"','let name=b"cl0se"'),
    ("if a>=0x8000000000000000: return 0","if a>0x8000000000000000: return 0"),
    ("if op==3: return a|(b<<1)","if op==3: return a|(b<<2)"),
    ("f64_from_bits(a)>f64_from_bits(b)","f64_from_bits(a)>=f64_from_bits(b)"),
    ("or b!=0: return 29","or b!=0: return 28"),
    ("if b!=4: return 0","if b!=5: return 0"),
    ("if c==0xffffffff: return -1","if c==0xffffffff: return -2"),
    ("if c==0: dst[n]=32","if c==0: dst[n]=63"),
    ("else if c<128: dst[n]","else if c<=128: dst[n]"),
    ("else if c<65536:","else if c<=65536:"),
    ("if dst.len-n<4: return -2","if dst.len-n<=4: return -2"),
    ("v:55296+(body>>10)","v:55296+(body>>11)"),
    ("v:56320+(body&1023)","v:56320+(body&511)"),
    ("while x>=10:","while x>10:"),
    ("if n>dst.len: return 0","if n>=dst.len: return 0"),
]

def install_effects(pkg,oracle):
    base=pkg/"src/jni"
    a=oracle/"adapter"
    path=base/"clipboard.rs"
    text=path.read_text()
    text=replace(text,cut(text,"    let Some(session)", "\n}"),(a/"clipboard.rs").read_text())
    text=replace(text,cut(text,"    if let Some(session)","\n}"),"""
    let op=crate::ah_k::ah_jni_clipboard(7,handle as u64,0,success as i32).unwrap();
    if matches!(op,8|9) { (*(handle as *mut Session)).clipboard.finish(ticket as u64,op==8); }
""")
    path.write_text(text)
    path=base/"dynamic_colours.rs"
    text=path.read_text()
    path.write_text(replace(text,cut(text,"    if handle == 0", "\n}"),(a/"palette.rs").read_text()))
    path=base/"raw.rs"
    path.write_text(path.read_text().split("pub(super) unsafe fn throw_refusal")[0].replace("{c_char, CString}","c_char")+(a/"throw.rs").read_text()+(a/"bytes.rs").read_text()+(a/"raw.rs").read_text())
