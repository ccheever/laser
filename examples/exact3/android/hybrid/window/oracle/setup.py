TARGETS = ["--lib", *[v for t in ("apps","ibex_carrier","regressions_1241","defect_spurious_history_entries","session","predictive_back") for v in ("--test",t)]]
WASM_TEST_FLAGS=["--wasm-ld-arg=-zstack-size=524288"]

def swap(s, name, change):
    start = s.index("{", s.index("fn "+name+"("))+1
    end = s.index("\n    }", start)
    return s[:start]+"\n"+change(s[start:end])+"\n"+s[end:]

def observe(s):
    s=swap(s,"from_bytes",lambda b: """
        let result=(||{""" + b + """})();
        emit(20,&[result.is_ok() as u8],if result.is_ok(){&[1,2,3]}else{&[1,0]});
        result""")
    s=s.replace("fn url_named(","fn original_url_named(")
    s=swap(s,"resize_window",lambda b:b.replace("let bottom =","let x=loan::resize(window,bars,keyboard,policy,safe);let bottom =")
        .replace("return None;","capture_resize(&x,0,viewport,edges,bottom,0.);return None;",1)
        .replace("self.resize(viewport","capture_resize(&x,1,viewport,edges,bottom,0.);self.resize(viewport")
        .replace("let verdict =","capture_resize(&x,2,viewport,edges,bottom,gap);let verdict =")
        .replace("if !matches!(verdict","action(5,[verdict as u64,0,0,0],matches!(verdict,Verdict::Accepted|Verdict::Idle) as u32);if !matches!(verdict"))
    s=s.replace("let _ = self.engine.resize_with_sample(sample);",FOLD+'emit(4,&narrow(&x),&narrow(&fold_words(sample.fold)));let _ = self.engine.resize_with_sample(sample);')
    s=s.replace("let url = if initial_url.is_empty() {","let x="+SLOTS+"; let mut flags=0;let url = if initial_url.is_empty() {flags|=1;")
    s=s.replace("if insets != SafeAreaInsets::default() {","if insets != SafeAreaInsets::default() {flags|=2;")
    s=s.replace("Some(bytes) => exact_engine_api::KeptAnswers::open_kept(&mut engine, url, bytes),","Some(bytes) => {flags|=4;exact_engine_api::KeptAnswers::open_kept(&mut engine, url, bytes)},")
    s=s.replace("open_res.map_err","if open_res.is_err() && saved_nav.is_none(){action(1,x,flags);}open_res.map_err")
    s=s.replace("let _ = engine.restore_nav_snapshot(bytes);","flags|=8;let _ = engine.restore_nav_snapshot(bytes);")
    s=s.replace("let mut session = Self::from_engine(engine);","action(1,x,flags);let mut session = Self::from_engine(engine);")
    s=swap(s,"open_url_at",lambda b:b.replace("Ok(_) => {","Ok(_) => {action(2,[1,0,0,0],3);").replace("Err(e) => {","Err(e) => {action(2,[0,0,0,0],4);"))
    s=swap(s,"restore_nav_snapshot",lambda b:b.replace("Ok(()) => true,","Ok(()) => {action(3,[1,0,0,0],1);true},").replace("Err(e) => {","Err(e) => {action(3,[0,0,0,0],4);"))
    return swap(s,"sync_auth_fence_at",lambda b:b.replace("if changed {","action(4,[changed as u64,0,0,0],if changed{3}else{0});if changed {"))

FOLD = "let x=[w.to_bits(),h.to_bits(),dual_screen as u32,horizontal as u32,hinge_x,hinge_w,hinge_y,hinge_h];"
SLOTS = "loan::slots(initial_url,insets,kept,saved_nav)"

def adapt(s):
    s=swap(s,"from_bytes",lambda b:"""
        assert_eq!(k::ah_window_from_bytes(0,true).unwrap(),1);
        let plan = exact_plan::Plan::decode(plan_bytes);
        match k::ah_window_from_bytes(1,plan.is_ok()).unwrap() {
            0 => Err(plan.err().unwrap().to_string()),
            2 => {
                let app = exact_core_engine::ExactApp::new(plan.unwrap());
                assert_eq!(k::ah_window_from_bytes(2,true).unwrap(),3);
                Ok(Self{app})
            }
            _ => unreachable!(),
        }""")
    start=s.index("pub(crate) fn url_named(")
    s=s[:s.index("/// A refused URL")]+s[s.index("#[cfg(test)]",start):]
    s=swap(s,"resize_window",lambda b:"""
        let x=loan::resize(window,bars,keyboard,self.engine().keyboard_policy(),safe);
        let mut y=[0;9];
        let call=k::ah_window_resize_window(&x,&mut y).unwrap();
        if call==0 {return None;}
        let viewport=loan::view(&y);
        let edges=loan::insets(&y);
        match call {
            1=>{self.resize(viewport,edges,now_ms);}
            2=>{
                let mut sample=self.engine().viewport_sample();
                sample.width=viewport.width;
                sample.height=viewport.height;
                sample.font=viewport.font;
                sample.safe_area=edges;
                sample.keyboard_height=keyboard;
                let verdict=self.engine_mut().resize_placed(sample,f32::from_bits(y[8]));
                self.pump_loader(now_ms);
                if action(5,[verdict as u64,0,0,0])==0{return None;}
            }
            _=>unreachable!()
        }
        Some(f32::from_bits(y[7]))""")
    s=swap(s,"set_viewport_fold",lambda b:b[:b.index("sample.fold =")]+FOLD+"sample.fold=fold_words(&x);let _=self.engine.resize_with_sample(sample);")
    s=s.replace("let url = if initial_url.is_empty() {","let flags=action(1,"+SLOTS+");let url = if flags&1!=0 {")
    s=s.replace("if insets != SafeAreaInsets::default() {","if flags&2!=0 {")
    s=s.replace("kept.filter(|b| !b.is_empty())","kept.filter(|_| flags&4!=0)").replace("saved_nav.filter(|b| !b.is_empty())","saved_nav.filter(|_| flags&8!=0)")
    s=swap(s,"open_url_at",lambda b:"""
        let result=self.engine.open(url);
        let flags=action(2,[result.is_ok() as u64,0,0,0]);
        if flags&2!=0 {self.pump_loader(now_ms);}
        if flags&4!=0 {
            let e=result.err().unwrap();
            self.error=format!("open {} failed: {:?} ({})",url_named(url),e.reason,e.fix);
        }
        flags&1!=0""")
    s=swap(s,"restore_nav_snapshot",lambda b:"""
        let result=self.engine.restore_nav_snapshot(bytes);
        let flags=action(3,[result.is_ok() as u64,0,0,0]);
        if flags&4!=0 {self.error=result.err().unwrap();}
        flags&1!=0""")
    return swap(s,"sync_auth_fence_at",lambda b:"""
        let flags=action(4,[self.engine.sync_auth_fence() as u64,0,0,0]);
        if flags&2!=0 {self.pump_loader(now_ms);}
        flags&1!=0""")

def extra(pkg,oracle):
    with (pkg/"tests/defect_spurious_history_entries.rs").open("a") as out:
        out.write("\n#[test] fn ah_history_hostless(){verify_hostless_history_entries();}\n")
    with (pkg/"src/window.rs").open("a") as out:
        out.write("\n"+(oracle/"boundary.rs").read_text())

def patch(pkg,oracle,capture):
    p=pkg/"src/window.rs"
    s=(observe if capture else adapt)(p.read_text())
    s+="\nmod loan {\n"+(oracle/"loan.rs").read_text()+"\n}\n"
    p.write_text(s+(oracle/("trace.rs" if capture else "adapter/window.rs")).read_text())

def prepare(pkg,oracle):
    patch(pkg,oracle,True)
    extra(pkg,oracle)
    return TARGETS

def trace_counts(work):
    p=work/"trace.txt"
    rows=p.read_text().splitlines()
    unique=sorted(set(rows))
    p.write_text("\n".join(unique)+"\n")
    return dict(observed=len(rows),unique=len(unique))

def install(pkg,oracle):
    patch(pkg,oracle,False)
    return {
        "ah_window_from_bytes":("0","exact_android","a_refused_url_is_named"),
        "ah_window_url_named":("256","exact_android","a_refused_url_is_named"),
        "ah_window_actions":("0","exact_android","a_refused_url_is_named"),
        "ah_window_resize_window":("0","exact_android","keyboard_policy_keeps_ime"),
        "ah_window_set_viewport_fold":("false","regressions_1241","viewport_fold_separating"),
    }

OP_BYPASSES={
    "ah_window_actions@1":("0","exact_android","ah_window_boundary"),
    "ah_window_actions@2":("0","exact_android","a_refused_url_is_named"),
    "ah_window_actions@3":("0","exact_android","ah_window_boundary"),
    "ah_window_actions@4":("1","exact_android","ah_window_boundary"),
    "ah_window_actions@5":("0","exact_android","keyboard_policy_keeps_ime"),
}

CHANGES=[
    ("if op==1 or op==2: return ah_app_reply","if op==2: return ah_app_reply"),
    ("if b>=a or a!=a","if b>a or a!=a"),
    ("n==0 and c<=32","n==0 and c<32"),
    ("n>64: return ah_wn_label","n>=64: return ah_wn_label"),
    ("c!=43 and c!=45","c!=44 and c!=45"),
    ("dst[n]=c|32","dst[n]=c"),
    ("src.read_u32_le(i)==run","src.read_u32_le(i)!=run"),
    ("if not last: return n","if last: return n"),
    ("policy<2: bottom","policy<1: bottom"),
    ("w<=0.0 or h<=0.0","w<0.0 or h<=0.0"),
    ("bar-keyboard","bar+keyboard"),
    ("if safe: dst[8]=dst[7]","if safe: dst[8]=0"),
    ("lead+span<axis","lead+span<=axis"),
    ("axis*0.5","axis*0.25"),
    ("dst[13+a]=f32_to_bits(second)","dst[13+a]=f32_to_bits(first)"),
    ("x[3]!=0: flags=flags|8","x[3]!=0: flags=flags|4"),
    ("x[0]==0 or x[0]==2","x[0]==0 or x[0]==1"),
]
