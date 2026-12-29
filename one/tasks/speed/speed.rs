use std::{sync::mpsc::sync_channel, thread, time::Instant};
fn work(seed: &mut u64, sum: &mut u64, x: u64, unit: u64) -> u64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    let many = if (*seed >> 40) % 10 == 0 { unit * 10 } else { unit };
    let mut h = x ^ *seed;
    for _ in 0..many { h = (h ^ (h >> 29)).wrapping_mul(0x9e3779b97f4a7c15); }
    *sum = sum.wrapping_add(h);
    h
}
fn main() {
    let v: Vec<String> = std::env::args().collect();
    let n: u64 = v[2].parse().unwrap();
    let k: usize = v.get(3).map_or(0, |x| x.parse().unwrap());
    let unit: u64 = v.get(4).map_or(0, |x| x.parse().unwrap());
    let t = Instant::now();
    let sum = match v[1].as_str() {
        "frames" => {
            let (full, to_show) = sync_channel::<(u32, Vec<u8>)>(2);
            let (empty, to_film) = sync_channel(2);
            for _ in 0..2 { empty.send((0, vec![0u8; k])).unwrap(); }
            let film = thread::spawn(move || for i in 1..=n { let (_, mut f) = to_film.recv().unwrap(); f.fill(i as u8); if full.send((i as u32, f)).is_err() { break } });
            let mut sum = 0u64;
            while let Ok((i, f)) = to_show.recv() { for p in &f { sum = sum.wrapping_add(*p as u64); } let _ = empty.send((i, f)); }
            film.join().unwrap();
            sum
        }
        "small" => {
            let (a, b) = sync_channel(1024);
            let h = thread::spawn(move || for i in 1..=n { a.send(i).unwrap() });
            let mut sum = 0u64;
            while let Ok(x) = b.recv() { sum = sum.wrapping_add(x); }
            h.join().unwrap();
            sum
        }
        "fro" => {
            let (a, b) = sync_channel::<u64>(1);
            let (c, d) = sync_channel::<u64>(1);
            let h = thread::spawn(move || while let Ok(x) = b.recv() { if c.send(x + 1).is_err() { break } });
            let (mut sum, mut x) = (0u64, 0u64);
            for i in 0..n { a.send(x).unwrap(); let y = d.recv().unwrap(); sum = sum.wrapping_add(y); x = y + 1; if i + 1 == n { break } }
            drop(a); h.join().unwrap();
            sum
        }
        _ => {
            let (a, b) = sync_channel::<u64>(k); let (c, d) = sync_channel::<u64>(k); let (e, f) = sync_channel::<u64>(k);
            let one = thread::spawn(move || { let (mut s, mut t) = (1, 0); for i in 1..=n { a.send(work(&mut s, &mut t, i, unit)).unwrap() } });
            let two = thread::spawn(move || { let (mut s, mut t) = (2, 0); while let Ok(x) = b.recv() { c.send(work(&mut s, &mut t, x, unit)).unwrap() } });
            let three = thread::spawn(move || { let (mut s, mut t) = (3, 0); while let Ok(x) = d.recv() { e.send(work(&mut s, &mut t, x, unit)).unwrap() } });
            let (mut s, mut t) = (4, 0);
            while let Ok(x) = f.recv() { let h = work(&mut s, &mut t, x, unit); t = t.wrapping_add(h); }
            one.join().unwrap(); two.join().unwrap(); three.join().unwrap();
            t
        }
    };
    println!("{:.6} {}", t.elapsed().as_secs_f64(), sum);
}
