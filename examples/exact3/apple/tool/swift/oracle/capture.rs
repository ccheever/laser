#[cfg(test)]
thread_local!{static SWIFT_CASE:std::cell::Cell<&'static str>=const{std::cell::Cell::new("")};}
#[cfg(test)]
fn save(row: serde_json::Value) {
    use std::io::Write;
    let path = std::env::var_os("SWIFT_TRACE").unwrap();
    let mut f=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
    SWIFT_CASE.with(|t|writeln!(f,"{}\t{row}",t.get()).unwrap());
}

#[cfg(test)]
impl SwiftHooks {
    fn capture(&self, part: &str, answer: &str) {
        let shared=self.window_host && self.in_app_abi && self.delivery==DeliveryHooks::View;
        let [session,viewport,owner,app]=self.provider_loans(shared);
        save(serde_json::json!([part,self.swift_bits().to_vec(),session,viewport,owner,app,
              self.auth.as_deref().unwrap_or_default(),self.world_surface.as_deref().unwrap_or_default(),
              self.contacts(),answer]));
    }

    fn trace_emit(&self, dst:&mut String) {
        let pos=dst.len();
        self.emit(dst);
        self.capture("emit",&dst[pos..]);
    }

    fn trace_host(&self, dst:&mut String) {
        let pos=dst.len();
        self.emit_host_hooks(dst);
        self.capture("host",&dst[pos..]);
    }
}

#[cfg(test)]
fn framed(items: impl IntoIterator<Item=impl AsRef<[u8]>>) -> Vec<u8> {
    let mut dst=vec![];
    for item in items {
        let s=item.as_ref();
        dst.extend((s.len() as u32).to_le_bytes());
        dst.extend(s);
    }
    dst
}

#[test]
fn swift_reference() {
    use serde_json::json;
    for mask in 0..32 {
        let b=|x| mask & x != 0;
        save(json!(["launch",mask,launch_hooks(b(1),b(2),b(4),b(8),b(16))]));
        if mask<16 {
            let mut output=String::new();
            row_raster::emit_row_raster_hooks(&mut output,b(1),b(2),b(4),b(8));
            save(json!(["raster",mask,output]));
        }
    }
    for (i,s) in [IBEX_CARRIER_C_HEADER,TIER2_TEXT_C_HEADER,TIER2_STRESS_LAB_C_HEADER,
        WORKER_ENGINE_C_HEADER,row_raster::WORKER_ENGINE_HOOKS,row_raster::ROW_RASTER_HOOKS,
        DELIVERY_HOOKS,ORIGIN_DELIVERY_HOOKS].into_iter().enumerate() {
        save(json!(["header",i,s]));
    }
    for resident in [false,true] {
        for (create,measure) in [("create","measure"),("exact_session_create","measureText"),("é",""),("","")] {
            save(json!(["session",create,measure,resident,create_app_session(create,measure,resident)]));
        }
        let hooks=SwiftHooks{row_recycle:true,row_raster:resident,scroll:true,..Default::default()};
        hooks.capture("list",&emit_row_raster_list_links(resident));
    }
    let mut image=String::new();
    emit_image_loader_hooks(&mut image);
    SwiftHooks{images:true,..Default::default()}.capture("image",&image);
    for cat in ["rust-native","rust","vectors-admission-images","typography","-images","vectors","vectors-native-images"] {
        for piece in ["session","inputs","image_reports","image_reports_extra"] {
            for flags in 1..4 {
                let target="aarch64-apple-ios-sim";
                let (package,library,args)=optional_feature_archive_args(target,cat,piece,flags&1!=0,flags&2!=0);
                let all=[package,library].into_iter().chain(args);
                save(json!(["args",target,cat,piece,flags,framed(all)]));
            }
        }
    }
    let mut seed=0x7f31ab83u32;
    for i in 0..12 {
        let mut h=SwiftHooks::default();
        let mut bits=[0u8;105];
        for bit in &mut bits {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            *bit=(seed>>31) as u8;
        }
        /* seed */
        h.delivery=[DeliveryHooks::Account,DeliveryHooks::Origin,DeliveryHooks::View,DeliveryHooks::None][i%4];
        h.auth=Some("auth 🦊\n".into());
        h.world_surface=Some("view".into());
        h.contact_surfaces=vec!["a".into(),"中".into()];
        h.trace_emit(&mut String::new());
    }
}
