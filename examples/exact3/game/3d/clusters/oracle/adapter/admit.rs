fn from_lamp(v: g3_native::G3Lamp) -> Lamp {
    Lamp {
        colour: [v.red, v.green, v.blue].map(f32::from_bits),
        intensity: f32::from_bits(v.intensity),
        range: f32::from_bits(v.range),
    }
}
impl Lamp {
    pub fn new(colour: [f32; 3], intensity: f32, range: f32) -> Self {
        let [r, g, b] = colour.map(f32::to_bits);
        from_lamp(g3_native::g3_lamp_new(r, g, b, intensity.to_bits(), range.to_bits()).unwrap())
    }
}
impl Spot {
    pub fn new(colour: [f32; 3], intensity: f32, range: f32, inner: f32, outer: f32) -> Self {
        let lamps = [Lamp::new(colour, intensity, range)];
        let s = g3_native::g3_spot_new(0, inner.to_bits(), outer.to_bits()).unwrap();
        Spot {
            lamp: lamps[s.lamp as usize],
            inner: f32::from_bits(s.inner),
            outer: f32::from_bits(s.outer),
        }
    }
}
fn lamp_input(tag: u32, l: Lamp, angles: [f32; 2]) -> [u32; 8] {
    let [r, g, b] = l.colour.map(f32::to_bits);
    [
        tag,
        r,
        g,
        b,
        l.intensity.to_bits(),
        l.range.to_bits(),
        angles[0].to_bits(),
        angles[1].to_bits(),
    ]
}
fn admitted<'a>(c: &Changes<'a>) -> Vec<(&'a Owner, u32, Option<(Lamp, [f32; 2], u32)>)> {
    let lamps = c.of::<Lamp>().map(|(owner, value)| {
        (
            owner,
            crate::producer::LAMP_PART,
            value.map_or([0; 8], |l| lamp_input(1, *l, [0.; 2])),
        )
    });
    let spots = c.of::<Spot>().map(|(owner, value)| {
        (
            owner,
            crate::producer::SPOT_PART,
            value.map_or([0; 8], |s| lamp_input(2, s.lamp, [s.inner, s.outer])),
        )
    });
    let entries: Vec<_> = lamps.chain(spots).collect();
    let input = entries.iter().flat_map(|e| e.2).collect::<Vec<_>>();
    let mut rows = vec![0; input.len()];
    match g3_native::g3_lamp_batch(&input, &mut rows).unwrap() {
        0 => {}
        2 => panic!("L-cone: give finite half angles 0 <= inner < outer <= pi/2"),
        3 => panic!("L-values: give finite nonnegative colour, intensity and range"),
        _ => panic!("bad lamp input loan"),
    }
    entries
        .into_iter()
        .zip(rows.chunks_exact(8))
        .map(|((owner, part, input), r)| {
            let value = (input[0] != 0).then(|| {
                let lamp = Lamp {
                    colour: [r[0], r[1], r[2]].map(f32::from_bits),
                    intensity: f32::from_bits(r[3]),
                    range: f32::from_bits(r[4]),
                };
                (lamp, [r[5], r[6]].map(f32::from_bits), r[7])
            });
            (owner, part, value)
        })
        .collect()
}
