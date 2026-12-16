// Same public calls in stock and in the scratch overlay. No direct K calls.
use exact_engine_api::{*, reply_authority::{ReplyEpoch,ReplyStamp}};
mod protocol;

fn main() {
    protocol::vectors();
    for input in ["-0.0","5e-324","18446744073709551615","-1","true","[1,2]","{}",
        r#"{"observed_ms":0,"ingress_ms":-0.0,"unused":[null,{"key":true}]}"#,
        r#"{"ingress_ms":2,"observed_ms":1e-45}"#,
        r#"{"ingress_ms":-1,"observed_ms":0}"#,
        r#"{"ingress_ms":true,"observed_ms":2}"#,
        r#"{"ingress_ms":-1,"ingress_ms":2,"observed_ms":0}"#] {
        println!("reading {:?}",serde_json::from_str::<Arrival>(input).map(|a|serde_json::to_string(&a).unwrap()));
    }
    let a=Arrival::try_from(3.).unwrap().with_observation(5.).unwrap();
    println!("clock {:?} {:?} {}",a.ms(),a.observed_ms(),a==a);
    #[cfg(exact_native)]
    {
    let (record,data)=scroll_observation(7,5,exact_scene::Target::new(1,2,3),0.5,1.,true);
    println!("text {:?} {}",observation_text(record,&data),ShownInput::text(1,"abc".into(),true).into_parts().1);
    }
    let mut epoch=ReplyEpoch::default();
    let (info,stamp)=epoch.issue_for_owner(7,8,9);
    let c=epoch.construction(7);
    println!("reply {:?} {:?} {:?} {:?}",epoch.check_construction(7,&c,|_|true),
        epoch.admit(7,&info,&stamp,|_|Some((9,Verdict::Accepted))),stamp.scene_generation(),serde_json::to_string(&stamp));
    for wire in ["0","1","-1","4294967295","18446744073709551615"] {
        println!("stamp {:?}",serde_json::from_str::<ReplyStamp>(wire).map(|s|s.scene_generation()));
    }
    epoch.rotate();
    #[cfg(exact_canvas_draw)]
    {
    let d=DrawSession::new(7).advance();
    let ack=CanvasAcknowledgement::new(&d,Acknowledgement::new(7,5,2));
    println!("draw {} {:?}",d.stamp()==d.stamp(),ack.for_incarnation(&d));
    }
    let rect=SegmentRect::new(-3.,2.,4.,5.);
    let mut fold=ViewportFold::continuous();
    fold.cols=2;
    fold.segment_count=2;
    fold.segments[1]=rect;
    println!("fold {} {:?} {:?} {:?}",rect.is_valid(),fold.validate(),fold.segment(1,0),fold.segment(2,0));
    let mut invalid=rect;
    invalid.width=-1.;
    println!("negative {}",invalid.is_valid());
    for regions in [LayoutRegions::none(),LayoutRegions::some([[4.,3.,2.,1.];5])] {
        println!("edges {:?} {:?} {:?}",regions.validate(),regions.edges_or(1,[7.;4]),regions.edges_or(9,[7.;4]));
    }
    for code in 0..=11 {
        let mut s=ViewportSample::from_viewport(DEFAULT_VIEWPORT);
        match code {
            0=>println!("sample {:?} {:?}",s.viewport(),s.layout_env()),
            1=>s.width=-1.,
            2=>s.safe_area.left=-1.,
            3=>s.keyboard_height=-1.,
            4=>s.regions=LayoutRegions::some([[f32::NAN;4];5]),
            5=>s.fold.posture=2,
            6=>s.fold.cols=0,
            7=>s.fold.cols=5,
            8=>s.fold.segment_count=1,
            9=>s.fold.cols=2,
            10=>s.fold.hinge_w=-1.,
            _=>{s.fold=fold;s.fold.segments[0]=invalid;}
        }
        println!("validate {code} {:?}",s.validate());
    }
}
