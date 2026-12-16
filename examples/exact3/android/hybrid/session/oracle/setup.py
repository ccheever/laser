import re

WASM_TEST_FLAGS=["--wasm-ld-arg=-zstack-size=524288"]
TARGETS=["--lib",*[v for name in ("session","apps","ibex_carrier","dynamic_colours","flight_1247","predictive_back","dialogs","native_views","http_transport","defect_pointer_occlusion") for v in ("--test",name)]]

def section(s,name):
    m=re.search(r"^    (?:pub(?:\(crate\))? )?fn "+name+r"\(",s,re.M)
    assert m,name
    start=s.index("{",m.end())+1
    end=s.index("\n    }",start)
    return s[:start],s[start:end],s[end:]

def swap(s,name,body):
    a,b,c=section(s,name)
    return a+"\n"+(body(b) if callable(body) else body)+"\n"+c

def events(s,name,kind,capture):
    a,b,c=section(s,name)
    k=str(kind)
    if name=="run_displayed": k="if _activates{1}else{2}"
    guard=""
    if name in ("back","back_if_visit"):
        expected="None" if name=="back" else "Some(expected_visit)"
        gate=b[b.index("if !")+3:b.index("|| self.engine_mut().post_back_fenced")].strip()
        guard=f"let fence=session_loan::fence(self,{expected});"
        if capture:
            guard+=f"let allowed=!({gate});session_loan::route(4,fence,allowed as u64);if !allowed{{return false;}}"
        else:
            guard+="if session_loan::route(4,fence)==0{return false;}"
        b="if "+b[b.index("self.engine_mut().post_back_fenced"):]
    if name=="submit":
        start=b.index("if !self.snapshot.accepts_target")
        b=b[:start]+"if !session_loan::target(&self.snapshot,revision,node,generation,true){return false;}\n"+b[b.index("let identity ="):]
    if kind==5 or kind==6:
        start=b.index("if self.engine_mut()")
    else:
        start=b.index("if exact_engine_api::ShownInputs")
    post=b[start+3:b.index("!= Verdict::Queued",start)].strip()
    run="self.run_engine()" if kind==5 else "self.drain_engine()"
    tail=b[b.index("let v = "+run,start):]
    rest=""
    if name in ("native_event","submit"):
        pos=tail.index("\n        }\n        #[cfg(not(exact_native))]")
        rest=tail[pos:]
        tail=tail[:pos]
    body=guard+f"let kind_id={k};let q={post};let x=[kind_id,q as u64,0,0,0];"
    if capture:
        body+="if q!=Verdict::Queued{session_loan::route(5,x,0);return false;}session_loan::route(5,x,"+("1" if kind==5 else "2")+");"
        pump="2"
        if name=="submit": pump="4"
        if name=="run_displayed": pump="if _activates{4}else{2}"
        result="v == Verdict::Accepted" if kind==3 else "matches!(v, Verdict::Accepted | Verdict::Idle"+(" | Verdict::Dropped" if kind==5 else "")+")"
        if kind==6:
            result="accepted"
            tail=tail.replace("self.pump_loader(now_ms);","let shown=self.engine().last_dispatch_verdict();self.pump_loader(now_ms);")
        at=tail.rindex(result)
        tail=tail[:at]+"session_loan::finish(kind_id,"+("shown" if kind==6 else "v")+","+pump+","+result+")"+tail[at+len(result):]
        body+=tail
    else:
        body+="""let v=match session_loan::route(5,x){0=>return false,1=>self.run_engine(),2=>self.drain_engine(),_=>unreachable!()};"""
        if kind==6: body+="let _=v;let v=self.engine().last_dispatch_verdict();"
        body+="self.ah_finish(kind_id,v,now_ms)"
    return a+b[:start]+body+rest+c

def library(s,capture):
    for name in ("press","text_with_capture"):
        def guarded(b):
            start=b.index("if !self")
            end=b.index("#[cfg",start)
            return b[:start]+"if !session_loan::target(&self.snapshot,revision,node,generation,false){return false;}\n"+b[end:]
        s=swap(s,name,guarded)
    for name,kind in [("run_displayed",1),("submit",3),("native_event",4),("scroll",5),("back",6),("back_if_visit",6)]:
        s=events(s,name,kind,capture)
    if capture:
        s=swap(s,"drain_engine",lambda b:b.replace("return last;","session_loan::route(2,[last as u64,v as u64,0,0,0],256|last as u64);return last;").replace("last = v;","session_loan::route(2,[last as u64,v as u64,0,0,0],v as u64);last = v;"))
        s=swap(s,"set_dark",lambda b:"let x=session_loan::dark(self,dark); let changed=(||{"+b+"})(); session_loan::route(1,x,self.dark as u64 | (self.pending_theme_refresh as u64)<<1 | (changed as u64)<<2);changed")
        s=swap(s,"no_open_dialogs",lambda b:"let x=session_loan::dialogs(self); let ok=(||{"+b+"})();session_loan::route(3,x,ok as u64);ok")
        s=swap(s,"text",lambda b:b.replace("self.text_with_capture(","let field=self.snapshot.row::<FieldHints>(node);session_loan::route(7,[field.is_some() as u64,field.map_or(0,|(h,_)|h.secure as u64),0,0,0],secure as u64);self.text_with_capture("))
        s=swap(s,"resize",lambda b:b.replace("v == Verdict::Accepted","session_loan::finish(7,v,2,v==Verdict::Accepted)"))
        for name in ("complete_http","fail_http_with"):
            s=swap(s,name,lambda b:b.replace("matches!(verdict, Verdict::Queued | Verdict::Accepted)","session_loan::finish(9,verdict,2,matches!(verdict, Verdict::Queued | Verdict::Accepted))"))
        s=swap(s,"set_surface_record","let v=self.engine.set_surface_record(name,Some(json)); session_loan::finish(8,v,0,matches!(v,Verdict::Accepted))")
        s=swap(s,"finish_boot",lambda b:b.replace("if insets !=","let x=session_loan::open(insets,kept);let mut action=0; if insets !=").replace("let _ = engine.resize_with_insets","action|=1;let _ = engine.resize_with_insets").replace("Some(bytes) => engine","Some(bytes) => {action|=2;engine").replace('format!("open_kept /: {error:?}"))?,','format!("open_kept /: {error:?}"))?},').replace("let mut out = Self::from_engine","session_loan::route(8,x,action);let mut out = Self::from_engine"))
        s=s.replace("self.dialogs.last_now_ms = self.dialogs.last_now_ms.max(now_ms);","let old=self.dialogs.last_now_ms;self.dialogs.last_now_ms=old.max(now_ms);session_loan::route(9,[old,now_ms,0,0,0],self.dialogs.last_now_ms);")
    else:
        s=install_library(s)
    return s

def engine(s,capture):
    a=s.index("pub fn check_colour_boot_admission(")
    b=s.index("{",a)+1
    end=s.index("\n}",b)
    if capture:
        args="let x=crate::session_loan::colour(plan,has_dynamic_colours,has_colour_scopes);"
        content=args+"let result:Result<(),String>=(||{"+s[b:end]+"})();crate::session_loan::admit(1,&x,result.as_ref().map(|_|false));result"
    else:
        content="crate::session_loan::admit(1,&crate::session_loan::colour(plan,has_dynamic_colours,has_colour_scopes)).map(|_|())"
    s=s[:b]+content+s[end:]
    a=s.index("pub(crate) fn open_ibc_carrier(")
    b=s.index("{",a)+1
    end=s.index("\n}",b)
    args="let x=crate::session_loan::carrier(engine,&ibc);"
    if capture:
        content=args+"""let result:Result<Option<exact_core_engine::ibex_carrier::IbexAppCarrier>,String>=(||{"""+s[b:end]+"""})();
        let decision=match &result{Ok(c)=>Ok(c.is_some()),Err(e) if e.starts_with("open_ibex_carrier:")=>Ok(true),Err(e)=>Err(e)};
        crate::session_loan::admit(2,&x,decision);result"""
    else:
        content=args+"""if !crate::session_loan::admit(2,&x)?{return Ok(None);}
        engine.open_ibex_carrier(ibc.unwrap(),exact_js_api::EngineConfig::default()).map(Some).map_err(|e|format!("open_ibex_carrier: {e}"))"""
    s=s[:b]+content+s[end:]
    a=s.index("    engine.set_native_button_sizing")
    b=s.index("    Ok(engine)",a)
    if capture:
        t="let options=crate::session_loan::settings(plan); let mut installed=0;\n"+s[a:b]
        for marker,bit in [("engine.set_native_button_sizing(true);",1),("engine.set_portable_symbols(true);",2),("engine.select_back_guards()?;",8),("engine.install_field_submit();",16),("engine.install_hover_receiver();",32)]:
            assert marker in t
            t=t.replace(marker,marker+f"installed|={bit};")
        t+="if cfg!(feature=\"back-to-first-tab\"){installed|=4;}crate::session_loan::route(10,options,installed);"
    else:
        t="""let flags=crate::session_loan::route(10,crate::session_loan::settings(plan));
        engine.set_native_button_sizing(flags&1!=0);
        engine.set_portable_symbols(flags&2!=0);
        engine.set_back_to_first_tab(flags&4!=0);
        if flags&8!=0{engine.select_back_guards()?;}
        if flags&16!=0{engine.install_field_policy();engine.install_field_submit();}
        #[cfg(exact_native_views)]
        if flags&32!=0{engine.install_key_receiver();engine.install_hover_receiver();}
        """
    s=s[:a]+t+s[b:]
    a=s.index("{",s.index("fn from_plan("))+1
    b=s.index("    let host = HostInputs",a)
    if capture:
        s=s[:a]+"""
    let result: Result<(),String>=(|| {
"""+s[a:b]+"""
        Ok(())
    })();
    crate::session_loan::plan_result(plan,&result);
    result?;
"""+s[b:]
    else:
        s=s[:a]+"\n    crate::session_loan::admit_plan(plan)?;\n"+s[b:]
        a=s.index("{",s.index("pub(crate) fn refuse_unlinked_ibc("))+1
        b=s.index("\n}",a)
        s=s[:a]+"\n    crate::session_loan::admit(2,&crate::session_loan::carrier(engine,&ibc)).map(|_|())"+s[b:]
        for name in ("images","video","dialogs","native_views"):
            at=s.index("fn refuse_unlinked_"+name+"(")
            s=s[:s.rindex("\n\n",0,at)]+s[s.index("\n}",at)+2:]
    return s

def handles(path):
    s=path.read_text()
    for predicate,args,count in [
        (" == 0 || flight_seq <= 0 || revision < 0 || generation < 0",
         "1,flight_seq as u64,revision as u64,generation as u64",2),
        (" == 0 || wire_kind < 0","2,wire_kind as u64,0,0",1),
        (" == 0 || token == 0","3,token as u64,0,0",1),
        (" == 0 || out_arr.is_null()","3,out_arr as u64,0,0",1),
        (" == 0 || name.is_null() || json.is_null()","4,name as u64,json as u64,0",1),
        (" == 0","0,0,0,0",28),(" != 0","0,0,0,0",1)]:
        old="if handle"+predicate+" {"
        assert s.count(old)==count,old
        prefix="if " if "!=" in predicate else "if !"
        s=s.replace(old,prefix+"crate::session_loan::dispatch(handle,"+args+") {")
    path.write_text(s)


def patch(pkg,oracle,capture):
    lib=pkg/"src/lib.rs"
    core=pkg/"src/core_engine.rs"
    f=oracle/"trace.rs" if capture else oracle/"adapter/session.rs"
    s=library(lib.read_text(),capture)
    if capture:
        s=swap(s,"quiet_interval",lambda b:b.replace("(lo as f32, hi as f32)",
            "{let result=(lo as f32,hi as f32);session_loan::quiet((lo,hi),result);result}"))
    else:
        import runpy
        handles(pkg/"src/jni.rs")
        s=runpy.run_path(str(oracle/"banks.py"))["install"](pkg,oracle,s)
        s=swap(s,"finish_boot",(oracle/"adapter/open.rs").read_text())
        s=swap(s,"quiet_interval",lambda b:b.replace("(lo as f32, hi as f32)",
            "{let pair=ah_k::ah_lib_quiet_interval(lo.to_bits(),hi.to_bits()).unwrap();(f32::from_bits(pair as u32),f32::from_bits((pair>>32) as u32))}"))
        constants=re.findall(r"^const AH_LIB_(\w+): u32=(\d+)$",(oracle.parent/"input.lsrk").read_text(),re.M)
        assert len(constants)==18
        for name,value in constants:
            s,n=re.subn(r"(const "+name+r": (?:u32|usize) = )[^;]+;",r"\g<1>"+value+";",s)
            assert n==1,name
        a,_,b=section(s,"pump_loader")
        s=a[:a.rindex("    pub(crate) fn pump_loader")]+b[len("\n    }"):]
        s=s.replace("pub struct Session {","pub struct Session {\n    ah_pump: [u64; 8],")
        s=s.replace("loader: Loader::new(","ah_pump: [0; 8],\n            loader: Loader::new(")
        s+="\n"
    lib.write_text(s+"\nmod session_loan {\n"+(oracle/"loan.rs").read_text()+f.read_text()+("" if capture else (oracle/"adapter/pump.rs").read_text())+"\n}\n")
    code=engine(core.read_text(),capture)
    if not capture:
        code=code[:code.index('#[cfg(all(feature = "ibex-carrier", not(exact_local_calls)))]')]
    core.write_text(code)
    import runpy
    runpy.run_path(str(oracle/"paragraph.py"))["bind"](pkg,oracle,capture)
    # Both the standalone and aggregate must pass the K-backed platform
    # into construction, with no shadow cache installed in the engine.
    assert "Box::new(CachedMeasure::new(measure))" in lib.read_text()
    assert "platform: Box<dyn StyledPlatform>" in code

def prepare(pkg,oracle):
    import os
    from pathlib import Path
    (Path(os.environ["TMPDIR"])/"abi/text_metrics.txt").unlink(missing_ok=True)
    scripted(pkg,oracle)
    patch(pkg,oracle,True)
    return TARGETS

def trace_counts(work):
    import runpy
    import sys
    from pathlib import Path
    # The text generator deliberately skips capture-only vector harvests.
    if sys.argv[2:3]!=["capture"]:
        runpy.run_path(str(Path(__file__).with_name("paragraph.py")))["metrics"](work)
    p=work/"trace.txt"
    rows=p.read_text().splitlines()
    unique=sorted(set(rows))
    p.write_text("\n".join(unique)+"\n")
    return dict(observed=len(rows),unique=len(unique))

def install_library(s):
    s=swap(s,"drain_engine","""let mut last=Verdict::Idle as u64;
        loop {
            let v=self.engine.run();
            let action=session_loan::route(2,[last,v as u64,0,0,0]);
            if action&256!=0 {return Verdict::ALL[(action&255) as usize];}
            last=action;
        }""")
    s=swap(s,"set_dark","""let action=session_loan::route(1,session_loan::dark(self,dark));
        self.dark=action&1!=0;
        self.pending_theme_refresh=action&2!=0;
        action&4!=0""")
    s=swap(s,"no_open_dialogs","session_loan::route(3,session_loan::dialogs(self))!=0")
    s=swap(s,"text","""let hints=self.snapshot.row::<FieldHints>(node);
        let x=[hints.is_some() as u64,hints.map_or(0,|(h,_)|h.secure as u64),0,0,0];
        self.text_with_capture(revision,node,generation,value,session_loan::route(7,x)!=0,now_ms)""")
    s=swap(s,"resize","""let v=self.engine_mut().resize_with_insets(viewport,insets);
        self.ah_finish(7,v,now_ms)""")
    for name in ("complete_http","fail_http_with"):
        s=swap(s,name,lambda b:b[:b.index("self.pump_loader(now_ms);")]+"self.ah_finish(9,verdict,now_ms)")
    s=swap(s,"set_surface_record","let v=self.engine.set_surface_record(name,Some(json));self.ah_finish(8,v,0)")
    return s.replace("self.dialogs.last_now_ms = self.dialogs.last_now_ms.max(now_ms);","self.dialogs.last_now_ms=session_loan::route(9,[self.dialogs.last_now_ms,now_ms,0,0,0]);")

def install(pkg,oracle):
    patch(pkg,oracle,False)
    entries=dict(ENTRIES)
    entries.update({name:(value,"exact_android","ah_session_storage_probe") for name,value in STORAGE.items()})
    return entries

ENTRIES = {
        **{name:(fault,"exact_android","cache_distinguishes_text_style") for name,fault in [
            ("ah_measure_runs","u32::MAX"), ("ah_measure_fixed","false"),
            ("ah_measure_start","0"), ("ah_measure_continue","0"),
            ("ah_measure_measure_paragraph","-2"), ("ah_measure_lookup","1"),
            ("ah_measure_insert","0") ]},
        "ah_core_engine_boot":("1","session","boots_preloads_delivers"),
        "ah_lib_boot_with_kept_and_ibc":("0","session","boots_preloads_delivers"),
        "ah_lib_quiet_interval":("0","session","boots_preloads_delivers"),
        "ah_index_reset":("false","session","boots_preloads_delivers"),
        "ah_retained_update":("0","session","boots_preloads_delivers"),
        "ah_lib_pump_loader":("0","session","boots_preloads_delivers"),
        "ah_session_admit":("0","dynamic_colours","check_colour_boot_admission_covers"),
        "ah_session_route":("258","exact_android","dark_mode_switches"),
        "ah_session_target":("false","session","a_box_with_a_press_handler")
    }

OP_BYPASSES={
    **{f"ah_measure_continue@{op}":("0","exact_android","cache_distinguishes_text_style")
       for op in (1,2,3)},
    "ah_session_admit@2":("0","ibex_carrier","corrupt_empty_or_missing_ibc"),
    "ah_session_route@2":("276","session","a_box_with_a_press_handler"),
    "ah_session_route@1":("0","exact_android","dark_mode_switches"),
    "ah_session_route@3":("0","flight_1247","stacked_modal_dismiss"),
    "ah_session_route@4":("0","flight_1247","stacked_modal_dismiss"),
    "ah_session_route@5":("0","session","a_box_with_a_press_handler"),
    "ah_session_route@6":("0","session","a_box_with_a_press_handler"),
}

CHANGES=[
    ("x[1]&127", "x[1]&111"),
    ('packages.eq_at(start,b"local/")','packages.eq_at(start,b"Local/")'),
    ("if previous==4: return 5", "if previous==4: return 6"),
    ("ah_se_quiet_bits(raw:hi)", "ah_se_quiet_bits(raw:lo)"),
    ("AH_LIB_FLAG_AX_LIVE_OFF: u32=402653184","AH_LIB_FLAG_AX_LIVE_OFF: u32=0"),
    ("reply.count!=0 or reply.handle!=0","reply.count!=0 and reply.handle!=0"),
    ("done<AH_SE_ROUNDS:", "done<15:"),
    ("if reply.status==5: h[7]=5","if reply.status==5: h[7]=2"),
    ("if s.len>dst.len: return AH_SE_SHORT","if s.len>=dst.len: return AH_SE_SHORT"),
    ("x[0]==0 and x[2]!=0","x[0]!=0 and x[2]!=0"),
    ("cl_plan_uses_accent_color(bindings:) or","cl_plan_uses_accent_color(bindings:) and"),
    ("if x[2]==2: return AH_SE_OPEN","if x[2]==2: return 0"),
    ('s:b"empty app.ibc bytecode','s:b"empty app.ibx bytecode'),
    ("if (missing&1)!=0","if (missing&1)==0"),
    ("if x[6]==0: return false","if x[6]!=0: return false"),
    ("if x[3]==0 or x[4]!=0","if x[3]==0 and x[4]!=0"),
    ("return x[7]==0 or","return x[7]!=0 or"),
    ("if x[3]!=0 or x[0]==x[4]","if x[3]!=0 and x[0]==x[4]"),
    ("if x[1]==2: return x[0]|256","if x[1]!=2: return x[0]|256"),
    ("if x[1]!=1: return 0","if x[1]==1: return 0"),
    ("if local!=0 and (kind==1 or kind==3)","if local!=0 and (kind==1 or kind==2)"),
    ("if v==4 and kind==5","if v==4 and kind==4"),
    ("if v==1 and kind==9","if v==0 and kind==9"),
    ("if x[2]!=0 and x[3]!=0: action=action|2","if x[2]!=0 or x[3]!=0: action=action|2"),
    ("if x[1]>x[0]: return x[1]","if x[1]<x[0]: return x[1]"),
    ("if x[1]!=0: installs=installs|8","if x[1]!=0: installs=installs|4"),
]


def scripted(pkg,oracle):
    import os
    import subprocess
    from pathlib import Path
    work=Path(os.environ["TMPDIR"])
    src=(pkg/"src/core_engine.rs").read_text()
    start=src.index("    const MAX_PUMP_ROUNDS:")
    body=src[start:src.index("\n}",start)]
    signature="fn stock(engine:&mut Engine,loader:&mut Loader,transport:&mut (),ibex:&mut Option<Carrier>,now_ms:u64){\n"
    first=src.index("pub(crate) fn refuse_unlinked_ibc(")
    unlinked=src[first:src.index("\n}",first)+2]
    pump=(oracle/"pump.rs").read_text().replace("fn main() {","fn main() { unlinked_cases();")
    (work/"pump.rs").write_text(pump+(oracle/"unlinked.rs").read_text()+unlinked+"\n"+
        (pkg/"src/ah_trace.rs").read_text()+signature+body+"\n}\n")
    subprocess.run(["rustc","--edition=2021","-O","pump.rs"],cwd=work,check=True)
    subprocess.run([work/"pump"],cwd=work,check=True,
                   env=dict(os.environ,AH_TRACE=str(work/"trace.txt")))

# Compare every generated entry used in the installed session to a
# wrong-answer control. The operation-specific guards are additional.
STORAGE = {
    "ah_handle_dispatch":"false",
    "ah_index_count":"0", "ah_index_get":"u64::MAX",
    "ah_index_set":"0", "ah_popped_view":"0", "ah_popped_publish":"0",
    "ah_session_edit":"0", "ah_session_member":"false", "ah_session_next":"u64::MAX",
    "ah_label_put":"1", "ah_label_find":"u64::MAX", "ah_label_reset":"false",
}

def extra(pkg,oracle):
    # This hook runs only in the standalone negative-control build.
    prod="\n".join((pkg/"src"/name).read_text() for name in
                    ["ah_banks.rs","lib.rs","core_engine.rs","measure.rs"])
    actual=set(re.findall(r"\b(?:k|ah_k)::(ah_\w+)\s*\(",prod))
    expected=set(ENTRIES)|set(STORAGE)
    assert actual==expected, (actual-expected,expected-actual)
    with (pkg/"src/ah_banks.rs").open("a") as out:
        out.write("\n#[cfg(test)] mod control {\n"+(oracle/"storage_probe.rs").read_text()+"\n}\n")
