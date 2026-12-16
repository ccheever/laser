fn main(){
    let e=CoreEngine {
        width:1.,height:2.,font:3.,url:"/".into(),session:Some(Session),
        queue:Size(3),turn:7,
        window:Window{fold:Fold{posture:1,cols:2,rows:3,separating:true},
            regions:Regions{present:true},keyboard_height:4.,rooted:true,back_to_first_tab:false,
            intents:Size(4),surface_messages:Size(5)},
        view:View{generation:6,scene:Scene(false,true,true),sites:Sites{roots:()}}
    };
    let options=CanonicalCoreOptions::default();
    let mut expected=e.canonical(options);
    match std::env::var("CE_INSPECT_ALTER").unwrap().as_str(){
        "ce_canonical"=>expected.bytes[0]^=0x40,
        "ce_inspect_plan_options"=>expected.bytes[37]^=8,
        "ce_inspect_chunk"=>for i in [0,24,25,37,38] {expected.bytes[i]^=0x40},
        "ce_inspect_work_start"=>expected.work_items+=1,
        _=>unreachable!(),
    }
    let from_k=e.adapted(options);
    let returned=if std::env::args().nth(1).as_deref()==Some("discard") {
        drop(from_k);
        e.canonical(options)
    } else {from_k};
    assert_eq!(returned,expected,"adapter discarded K output");
}
