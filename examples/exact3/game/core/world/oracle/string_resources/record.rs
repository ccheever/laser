use exact_game_core::*;
use exact_game_core::data::{Hasher, Writer};

#[derive(Clone,Data)]
struct Label(#[data(owned)] String);
components! { resources: [Label] }

struct Versioned;
impl Game for Versioned {
    type Args=();
    fn registration()->Registration { Registration::new().list(list()) }
    fn setup(_: &mut World,_:&()) {}
    fn tick(_: &mut World,_:&Input,_:&()) {}
}

fn main() {
    let mut trace=Vec::new();
    let mut sim=Sim::new::<Versioned>((),5,Identity::default()).unwrap();
    sim.hold_confirmation();
    let mut snapshots=[sim.checkpoint(),sim.checkpoint()];
    let mut state=0x9bba_7821u32;
    let mut counts=[0u32;7];
    for i in 0..192 {
        state=state.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut op=if i<19 { [0,1,3,2,4,2,5,6,1,1,5,2,6,3,4,2,5,1,0][i] }
                   else { (state>>13)%7 };
        if op==2 { sim.edit(|w| if w.try_resource::<Label>().is_none() { op=1; }); }
        let value=if op==1 || op==2 {
            match i%7 {
                0 => String::new(),
                1 => "λ\0葉🚋".into(),
                2 => "ab".repeat(12),
                3 => " ".into(),
                _ => format!("slot-{state}"),
            }
        } else { String::new() };
        counts[op as usize]+=1;
        match op {
            0 => {}
            1 => sim.edit(|w|w.insert_resource(Label(value.clone()))),
            2 => sim.edit(|w| {
                let mut row=w.resource_mut::<Label>();
                row.0="intermediate".into();
                row.0=value.clone();
            }),
            3|4 => snapshots[(op-3) as usize]=sim.checkpoint(),
            5|6 => sim.restore(&snapshots[(op-5) as usize]).unwrap(),
            _ => unreachable!(),
        }
        let mut writer=Writer::new();
        sim.edit(|w| {
            let v=w.try_resource::<Label>();
            writer.bool(v.is_some());
            if let Some(row)=&v { AnyResource::encode(&**row, &mut writer); }
        });
        let wire=writer.as_bytes();
        let mut hash=Hasher::new();
        hash.bytes(wire);
        assert_eq!(sim.hash(),sim.hash_uncached());
        trace.extend([op as u8,value.len() as u8,wire.len() as u8]);
        trace.extend(value.as_bytes());
        trace.extend(wire);
        trace.extend(hash.finish().to_le_bytes());
    }
    assert!(counts.iter().all(|n|*n>0));
    println!("{{\"counts\":{counts:?},\"bytes\":{}}}",trace.len());
    std::fs::write("resources.bin",trace).unwrap();
}
