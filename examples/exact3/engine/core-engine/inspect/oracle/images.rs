fn main(){
    let edges=[0u32,0x80000000,0x7f800000,0xff800000,0x7fc01234,1,0x80000001,0x7f801234];
    let mut x=0x5eeda17eu64;
    let mut count=0;
    for i in 0..1_000_000usize {
        let mut bits=|shift:usize|{
            x=x.wrapping_mul(6364136223846793005).wrapping_add(1);
            f32::from_bits(if i<edges.len(){edges[(i+shift)%edges.len()]}else{(x>>13) as u32})
        };
        let (width,height,font,keyboard_height)=(bits(0),bits(1),bits(2),bits(3));
        let b=|j:u32| (x>>j)&1!=0;
        let url=format!("{}{}",["","/","/π/","/\n🚆\0"][i%4],x);
        let e=CoreEngine {
            width,height,font,url,session:b(8).then_some(Session),queue:Size((x>>11) as usize),turn:x,
            window:Window{fold:Fold{posture:x as u8,cols:(x%4) as u8,rows:(x>>8) as u8,separating:b(9)},
                regions:Regions{present:b(10)},keyboard_height,rooted:b(11),back_to_first_tab:b(12),
                intents:Size(x as usize),surface_messages:Size(usize::MAX)},
            view:View{generation:x as u32,scene:Scene(b(15),b(16),b(17)),sites:Sites{roots:()}}
        };
        let options=CanonicalCoreOptions{include_raw_epoch_seed:b(0),omit_stamp_relation_seed:b(1),
            omit_first_slot_seed:b(2),omit_cached_resources_seed:b(3),force_opaque_seed:b(4),quadratic_rescan_seed:b(5)};
        assert_eq!(e.canonical(options),e.adapted(options),"case {i} seed {x}");
        count+=1;
    }
    println!("{count}")
}
