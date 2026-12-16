use exact_game_core::{data::fnv1a, Identity, Sim, Transform};
use exact_game_web_sounding::{sounds, Args, Hum, Orbit, Sounding, IDENTITY, PERIOD};
fn main() {
    let a = sounds();
    let bank = a.encode();
    let rows = a
        .buses()
        .map(|(id, n)| (id.0, n))
        .chain(a.sounds().map(|(id, n)| (id.0, n)));
    let names = format!(
        "{{{}}}",
        rows.map(|(id, n)| format!("\"{id:#018x}\":{n:?}"))
            .collect::<Vec<_>>()
            .join(",")
    );
    println!("pub fn test_bank() -> bool:\n\tvar b:FixedArray[u8,1190]=fixed_new()\n\tlet n=sounding_bank(edit b:b.as_mut_slice())\n\tif n!={} or gd_fnv1a(b.as_slice())!={}: return false",bank.len(),fnv1a(&bank));
    println!("\tvar d:FixedArray[u8,320]=fixed_new()\n\tlet m=sounding_names(edit dst:d.as_mut_slice())\n\treturn m=={} and gd_fnv1a(d.as_slice().take(m))=={}",names.len(),fnv1a(names.as_bytes()));
    println!("pub fn test_script() -> bool:\n\tif sounding_identity()!={}: return false\n\tvar p:FixedArray[f32,2]=fixed_new()\n\tvar hum=false",IDENTITY.logic);
    let mut s = Sim::new::<Sounding>(
        Args {
            bodies: 64,
            ..Args::default()
        },
        exact_game_drift::SEED,
        Identity::default(),
    )
    .unwrap();
    for group in 0..=12 {
        let mut h = 0xcbf29ce484222325u64;
        let start = group * 100;
        let end = (start + 100).min(PERIOD * 2 + 20);
        for t in start..end {
            let old = s
                .world()
                .query::<&Hum>()
                .iter()
                .map(|(_, h)| h.pitch)
                .next();
            let mut delivery = exact_game_core::Delivery::new(s.lifetime());
            s.step(1);
            let events = s
                .deliver(&mut delivery, exact_game_core::Policy::Live)
                .unwrap();
            let mut mask = 0u32;
            for event in events.iter() {
                if let exact_game_core::Outbound::Cue(c) = event {
                    if c.key.tick.0 != t || c.key.kind != exact_game_audio::PLAY.id {
                        continue;
                    }
                    let val = &c.payload;
                    for (name, flag) in [("blip", 1), ("bell", 2), ("hiss", 4), ("click", 8)] {
                        if val
                            .windows(8)
                            .any(|w| w == fnv1a(name.as_bytes()).to_le_bytes())
                        {
                            mask |= flag;
                        }
                    }
                }
            }
            let w = s.world();
            let now = w.query::<&Hum>().iter().map(|(_, h)| h.pitch).next();
            if old != now {
                mask |= match (old, now) {
                    (None, _) => 32,
                    (_, None) => 128,
                    _ => 64,
                };
            }
            let e = w.query::<&Orbit>().iter().next().unwrap().0;
            let v = w.require::<Transform>(e).0.translation;
            for x in [mask, v.x.to_bits(), v.z.to_bits()] {
                h = (h ^ x as u64).wrapping_mul(1099511628211);
            }
        }
        println!("\tvar h{group}:u64=0xcbf29ce484222325\n\tfor t in {start}..<{end}:\n\t\tlet m=sounding_tick(tick:as_u64(t),gust:false,hum:,edit position:p.as_mut_slice())\n\t\tif (m&32)!=0: hum=true\n\t\tif (m&128)!=0: hum=false");
        for x in ["m", "f32_to_bits(p[0])", "f32_to_bits(p[1])"] {
            println!("\t\th{group}=(h{group}^as_u64({x}))*%1099511628211");
        }
        println!("\tif h{group}!={h}: return false");
    }
    println!("\treturn true");
}
