// A plan that counts usize::MAX work items. Rust starts at one, so release
// Rust wraps to zero and a build with overflow checks panics. The adapter
// must do the same in each setting, never refuse where Rust answers.
fn main(){
    let mut count=0;
    for opened in [false,true] {
        for seeds in [0u32,1,2,63] {
            let e=CoreEngine {
                width:1.,height:2.,font:3.,url:"/w".into(),session:opened.then_some(Session),
                queue:Size(0),turn:7,
                window:Window{fold:Fold{posture:1,cols:2,rows:3,separating:true},
                    regions:Regions{present:true},keyboard_height:4.,rooted:true,back_to_first_tab:false,
                    intents:Size(4),surface_messages:Size(5)},
                view:View{generation:6,scene:Scene(false,true,true),sites:Sites{roots:()}}
            };
            let b=|i:u32| seeds>>i&1!=0;
            let options=CanonicalCoreOptions{include_raw_epoch_seed:b(0),omit_stamp_relation_seed:b(1),
                omit_first_slot_seed:b(2),omit_cached_resources_seed:b(3),force_opaque_seed:b(4),quadratic_rescan_seed:b(5)};
            let stock=std::panic::catch_unwind(||e.canonical(options));
            let adapted=std::panic::catch_unwind(||e.adapted(options));
            match (stock,adapted) {
                (Ok(a),Ok(b))=>assert_eq!(a,b,"opened {opened} seeds {seeds}"),
                (Err(_),Err(_))=>(),
                (a,b)=>panic!("opened {opened} seeds {seeds}: stock {:?} adapted {:?}",a.map(|c|c.work_items),b.map(|c|c.work_items)),
            }
            // Both sides took the intended branch: a panic only with checks.
            let wrapped=std::panic::catch_unwind(||e.canonical(options)).map(|c|c.work_items);
            match (opened,cfg!(checked)) {
                (true,true)=>assert!(wrapped.is_err()),
                (true,false)=>assert_eq!(wrapped.ok(),Some(0)),
                (false,_)=>assert_eq!(wrapped.ok(),Some(1)),
            }
            count+=1;
        }
    }
    println!("{count}");
}
