use contract::{Manifest, snapshot::{compile_entries,write_entries,shape_digest,STATE_SLOT,Declaration}};
use exact_plan::*;
mod transport;
include!("ts_body.rs");
fn record(p:&Plan,kind:&str,published:Option<Vec<u8>>) {
    let root=p.slots.iter().find(|s|s.owner.is_none()&&p.str(s.name)==STATE_SLOT).unwrap().ty;
    let (plan,text)=transport::plan(p);
    let digest=shape_digest(p);
    let ts=declaration(p,root,kind,&digest);
    if let Some(bytes)=published {assert_eq!(ts.as_bytes(),bytes);}
    println!("{}\t{}\t{}\t{}\t{}\t{}",root.0,plan.iter().map(u32::to_string).collect::<Vec<_>>().join(","),
        hex(&text),hex(kind.as_bytes()),digest,hex(ts.as_bytes()));
}
fn main(){
    let app=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/caltrain");
    let all=compile_entries(&app,&Manifest::read(&app).unwrap()).unwrap();
    let out=std::env::temp_dir().join(format!("activity-artifacts-{}",std::process::id()));
    std::fs::create_dir(&out).unwrap();
    write_entries(&all,&out).unwrap();
    let mut count=0;
    for (kind,e) in all {
        if let Declaration::Activity(_)=e.declaration {
            let bytes=std::fs::read(out.join("activities").join(format!("{kind}.d.ts"))).unwrap();
            record(&e.plan,&kind,Some(bytes));
            count+=1;
        }
    }
    assert_eq!(count,2);
    std::fs::remove_dir_all(&out).unwrap();
    artificial();
}
