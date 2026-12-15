
#[cfg(test)]
extern crate cd_bridge as k;

#[cfg(test)]
mod cd_retained {
    use super::terminal_surface::{Sample, Project};
    include!(concat!(env!("CD_HARNESS"), "/adapter/terminal_store.rs"));
}

#[test]
fn cd_generated_terminal_times() {
    use terminal_surface::{project, Sample, Samples};
    use std::{hint::black_box, mem::size_of, time::Instant};
    let inputs: Vec<_> = (0..32).map(|i| Sample {
        mode: "fullscreen".into(), images: "blocks".into(), printed: format!("row-{:02}", i/2),
        colors: 24, log: u64::MAX - i/2, seq: i/2,
    }).collect();
    let measure = |mut replace: &mut dyn FnMut(Sample) -> Option<Sample>| {
        let mut checksum = 0u64;
        let now = Instant::now();
        for i in 0..20_000 {
            let sample = black_box(&inputs[i % inputs.len()]).clone();
            if let Some(old) = black_box(replace(sample)) {
                checksum = checksum.rotate_left(7) ^ old.seq ^ old.log.rotate_left(9);
            }
        }
        (now.elapsed().as_nanos(), checksum)
    };
    for round in 0..=16 {
        let mut data: Data<true, true, true, true> = Data::default();
        data.terminal_surface = Some(Box::new(Samples {
            rows: vec![], sample: inputs[31].clone(), project,
        }));
        let mut retained = cd_retained::Samples::new(inputs[31].clone(), project);
        let mut matched = inputs[31].clone();
        let mut shipping = |next| data.replace_terminal_surface(next);
        let mut direct = |next| (matched != next).then(|| std::mem::replace(&mut matched, next));
        let mut laser = |next| retained.replace(next);
        let mut arms: [&mut dyn FnMut(Sample) -> Option<Sample>; 3] =
            [&mut shipping, &mut direct, &mut laser];
        let mut times = [(0,0); 3];
        for offset in 0..3 {
            let i = (round + offset) % 3;
            times[i] = measure(arms[i]);
        }
        assert_eq!(times[0].1, times[1].1);
        assert_eq!(times[0].1, times[2].1);
        assert_eq!(retained.sample(), inputs[31]);
        assert_eq!(data.terminal_surface.as_ref().unwrap().sample, inputs[31]);
        if round != 0 {
            println!("CD_REPLACE {} {} {} {} {} {} {}",round,times[0].0,times[1].0,
                times[2].0,size_of::<Samples>(),size_of::<cd_retained::Samples>(),size_of::<Sample>());
        }
    }
}
