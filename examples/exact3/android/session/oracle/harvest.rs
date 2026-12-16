use exact_android_session::runtime_vector::{HwuiVectorScene, HwuiHitTarget};
use exact_vector::record::{Record, Align, Node, Geometry, Shape, Paint, Cap, Join, Seg, try_encode};

fn scrub(scene: &HwuiVectorScene, x: f32) {
    let xs = scene.hit_targets.iter().map(|t| t.x.to_bits().to_string()).collect::<Vec<_>>();
    let i = scene.scrub_target(x).map_or(u32::MAX, |got| {
        scene.hit_targets.iter().position(|t| std::ptr::eq(t,got)).unwrap() as u32
    });
    println!("scrub\t{}\t{}\t{i}", xs.join(","), x.to_bits());
}

fn main() {
    facade_vectors();
    session_vectors();
    extra();
    include!("bomb.inc");
    let scene = include!("chart.inc");
    for x in [155.,300.,f32::NAN,8.,160.,312.,84.,236.,-1.,400.,f32::INFINITY,f32::NEG_INFINITY] {
        scrub(&scene,x);
    }
    let mut scene = scene;
    let mut seed=0x51ab_u32;
    for n in [0,1,2,4,5,17] {
        scene.hit_targets=(0..n).map(|i| HwuiHitTarget {
            x:(i/2) as f32 - 3., y:0., series_idx:0,point_idx:i,label:String::new()
        }).collect();
        for _ in 0..8 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            scrub(&scene,(seed%37) as f32 * 0.25 - 4.);
        }
    }
    // Audit F3 and F4. The public Vec may have been edited after decode.
    scene.hit_targets=[f32::NEG_INFINITY,-120.,-104.375,1.7925087e26,-16.5].into_iter()
        .enumerate().map(|(i,x)| HwuiHitTarget{x,y:0.,series_idx:0,point_idx:i as u32,label:String::new()}).collect();
    scrub(&scene,-2.25);
    targets("-1e-45|0|0|1|a\n-0|0|0|0|b");
}

#[path="../src/ranges.rs"]
mod ranges;
use exact_scene::{Revision, Array, Visit, Side, each_side};
use exact_android_session::{Drain, Loan};
use exact_engine_worker::Notification;
fn hex(data:&[u8])->String {
    data.iter().map(|b| format!("{b:02x}")).collect()
}
fn ranges() {
    fn emit(r:&Revision) {
        let view=ranges::RevisionView(r);
        for a in Array::SPELLINGS.split(' ').filter_map(Array::named) {
            let (_,n)=r.array(a);
            if n!=0 {println!("range\t{}\t{n}\t{}",a as u32,view.array(a).byte_len)}
        }
    }
    let mut r=Revision::default();
    r.header.revision=42;
    println!("range\t4294967295\t1\t{}",ranges::RevisionView(&r).header().byte_len);
    for a in Array::SPELLINGS.split(' ').filter_map(Array::named) {
        println!("range\t{}\t0\t{}",a as u32,ranges::RevisionView(&r).array(a).byte_len);
    }
    r.nodes.resize(3,Default::default());
    r.children.resize(2,0);
    r.removals.resize(5,Default::default());
    r.replaces.resize(7,Default::default());
    r.utf8.resize(23,0);
    emit(&r);
    struct All;
    impl Visit for All {
        fn side<R:Side>(&mut self) {
            let mut r=Revision::default();
            R::rows_mut(&mut r).resize(2,R::default());
            emit(&r)
        }
    }
    each_side(&mut All)
}
fn controls() {
    use exact_engine_api::Verdict;
    let ticket=u128::from_le_bytes(*b"0123456789abcdef");
    for (kind,revision) in [
        (0,Ok(None)),(1,Ok(Some(Loan{ticket,header:Default::default()}))),(2,Err("retry".into()))
    ] {
        let notifications=if kind!=2 {vec![]}else{vec![
            Notification::Opened{sequence:4,result:Ok("/".into())},
            Notification::Verdict{sequence:5,verdict:Verdict::Delayed},
            Notification::Stopped{unrun:vec![6,7],panicked:true},
        ]};
        println!("control\t{kind}\t{}\t{}",hex(Verdict::Delayed.fix().as_bytes()),hex(&Drain{revision,notifications}.control_record()));
    }
    let reason=exact_location::Reason::Table;
    let refusal=exact_engine_api::Refusal{reason,detail:"é".into(),fix:"try again"};
    let drain=Drain{revision:Ok(None),notifications:vec![Notification::Opened{sequence:u64::MAX,result:Err(refusal)}]};
    println!("control\t3\t{reason_code}\t{}",hex(&drain.control_record()),reason_code=reason as u32);
}

fn targets(s: &str) {
    let scene=HwuiVectorScene::decode(&[0;6],0,0,s,false).unwrap();
    let data=scene.hit_targets.iter().map(|t|format!("{},{},{},{},{}",t.x.to_bits(),t.y.to_bits(),t.series_idx,t.point_idx,hex(t.label.as_bytes()))).collect::<Vec<_>>();
    println!("targets\t{}\t{}",hex(s.as_bytes()),data.join(";"));
}
fn extra(){
    use exact_delivery::{ActiveRelease,ReleaseId,host::HostSession};
    for (staged,sequence,hash) in [(false,0,0),(true,0,0),(true,u64::MAX,255),(true,921,0xa4)] {
        let manifest_sha256=[hash;32];
        let release=if staged {ActiveRelease::Staged(ReleaseId{sequence,manifest_sha256})}else{ActiveRelease::Embedded};
        println!("release\t{staged}\t{sequence}\t{}\t{}",hex(&manifest_sha256),hex(HostSession::active_release_json(release).as_bytes()));
    }
    ranges();
    controls();
    for s in ["","\n","-0|+0|+1|2|a\r\n0|1|2|1|b|c\n-1|2|3|4|é","0|0|1|1|\n0|0|0|1|x\n0|1|3|0|z",
        "bad|0|0|0|x\n1|inf|0|0|\nNaN|1|0|0|\n1|1|0|0\n1|1|4294967296|0|x\n0|0|0|-1|x",
        "1e-38|1e-45|4294967295|4294967295|z\r","0|0|0|0|a\n5|0|0|0|b\n4|0|0|0|c\n3|0|0|0|d\n1|0|0|0|e"] {targets(s)}
    use exact_android_session::gestures::{AndroidGestureSession,haptic_wire_code};
    use exact_motion::gesture::HapticKind::*;
    for slop in [f64::NAN,0.,-1.,12.,f64::INFINITY,8.,f64::MIN_POSITIVE] {
        println!("slop\t{}\t{}",slop.to_bits(),AndroidGestureSession::new(slop).scaled_touch_slop().to_bits())
    }
    for h in [Selection,ImpactLight,ImpactMedium,Commit] {
        println!("haptic\t{}\t{}",h as u32,haptic_wire_code(h));
    }
    for s in ["01".repeat(32),"AF".repeat(32),"0".repeat(63),"0".repeat(65),"f".repeat(64),"g".repeat(64)] {
        println!("hex\t{}\t{}",s,exact_delivery::decode_hex(&s).map_or(String::new(),|d|hex(&d)));
    }
}
