// Feed the same public methods on both sides. A challenge changes only
// the result of one successful K call, inside the generated Rust binding.
// For each entry, report the observable effect, never its call count.
#[path="reference/lib.rs"]
mod stock;

macro_rules! observe_entry {
    ($module:ident,$entry:expr) => {{
        use $module as api;
        match $entry {
            "as_sdk" | "as_query" => {
                let mut buf=[0;92];
                buf[..2].copy_from_slice(b"34");
                VALUE.set(buf);
                format!("{}",api::api_level())
            }
            "as_bridge" => {
                RC.set(-57);
                format!("{}",unsafe{api::jni_on_load::<App>(VM.get())})
            }
            entry=>{
                STATE.set(Ndk{stage:4,code:48000,..Default::default()});
                let wake=Arc::new(AtomicU32::new(0));
                let copy=wake.clone();
                let pull=Arc::new(Pull(AtomicU32::new(0)));
                let mut stream=api::open_aaudio_stream(pull.clone(),Arc::new(move||{
                    copy.fetch_add(1,Relaxed);
                })).ok().unwrap();
                match entry {
                    "as_config"=>STATE.with_borrow(|n|format!("{:?}",n.config)),
                    "as_drive"=>stream.sample_rate_hz().to_string(),
                    "as_control" | "as_error"=>{
                        STATE.with_borrow_mut(|n|{n.stage=9;n.code=-12;});
                        match stream.request_start(){Ok(())=>"ok".into(),Err(e)=>e.0}
                    }
                    "as_pull" | "as_notify" | "as_wake"=>{
                        let (data,ptr)=STATE.with_borrow(|n|(n.data.unwrap(),n.ptr));
                        let mut out=[0f32;4];
                        unsafe{data(std::ptr::null_mut(),ptr,out.as_mut_ptr().cast(),2)};
                        format!("{} {} {}",pull.0.load(Relaxed),wake.load(Relaxed),stream.is_disconnected())
                    }
                    _=>panic!("no control for {entry}")
                }
            }
        }
    }}
}

fn challenge() {
    let entry=std::env::args().nth(1).unwrap();
    let expected=observe_entry!(stock,entry.as_str());
    let actual=observe_entry!(original,entry.as_str());
    // The masked variant still executes every candidate call but publishes
    // the original Rust answer. The same comparison must reject it.
    let published=if std::env::var_os("MASK_RETURN").is_some(){&expected}else{&actual};
    println!("{}",if published==&expected{"stock"}else{"changed"});
}
