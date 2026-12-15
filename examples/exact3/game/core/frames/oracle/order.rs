// Compiled below the gather fixture in scratch.
#[allow(dead_code)]
mod k {
    include!(env!("FRAME_ABI"));
}
thread_local! {
    static VISITS: std::cell::RefCell<Vec<u32>> = const { std::cell::RefCell::new(Vec::new()) };
}
struct Gather;
impl Game for Gather {
    type Args = Field;
    fn registration() -> Registration {
        Bare::registration()
    }
    fn setup(w: &mut World, f: &Field) {
        Bare::setup(w, f);
    }
    fn tick(w: &mut World, input: &Input, f: &Field) {
        Bare::tick(w, input, f);
    }
    fn present(w: &Read, p: &mut Present, _: &Settings) {
        p.each::<Tone>(w, |e, t, out| {
            VISITS.with_borrow_mut(|v| v.push(e.index));
            out.look(Shade(t.0));
        });
    }
}
fn stock(v: &mut Vec<u32>, scratch: &mut data::SortScratch, force: bool) {
    if force || !v.windows(2).all(|p| p[0] <= p[1]) {
        data::shared_sort_by_with(v, scratch, u32::cmp);
    }
    v.dedup();
}
fn vector(input: Vec<u32>, expected: Vec<u32>) {
    for force in [true, false] {
        let mut v = input.clone();
        let order = k::gc_frames_order(&mut v, force).unwrap();
        assert_eq!(&v[..order.count as usize], expected);
        if v.len()>1 {
            assert_eq!(order.comparisons == 0, !force && input.is_sorted());
        }
    }
    println!("{input:?}|{expected:?}");
}
fn main() {
    if std::env::args().nth(1).is_some() {
        bench();
        return;
    }
    headless::trace();
    turns::trace();
    world::trace();
    folds::trace();
    outside::trace();
    for n in [8000, 64000] {
        let mut s = Sim::new::<Gather>(Field { n, k: 500 }, 1, Identity::default()).unwrap();
        s.advance(2, &Settings::default());
        VISITS.with_borrow_mut(Vec::clear);
        s.step(1);
        assert_eq!(s.present(&Settings::default()).scopes_rerun, 500);
        vector((0..500).collect(), VISITS.take());
    }
    let mut seed = 0x7d80bce1u32;
    for n in 0..28 {
        let v = (0..n).map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            [u32::MAX,0,511,512,seed,seed%5][(seed>>16) as usize%6]
        }).collect::<Vec<_>>();
        let mut expected = v.clone();
        stock(&mut expected, &mut Default::default(), false);
        vector(v, expected);
    }
}
fn bench() {
    use std::hint::black_box;
    let input: Vec<u32> = (0..500).chain(250..750).collect();
    let mut v=input.clone();
    let mut scratch=Default::default();
    for round in 0..8 {
        let mut samples=[0;2];
        for i in [round%2,1-round%2] {
            let start=std::time::Instant::now();
            for _ in 0..2000 {
                v.clone_from(black_box(&input));
                if i==0 {
                    stock(&mut v,&mut scratch,false);
                } else {
                    let order=k::gc_frames_order(&mut v,false).unwrap();
                    v.truncate(order.count as usize);
                }
                assert!(black_box(&v).iter().copied().eq(0..750));
            }
            samples[i]=start.elapsed().as_nanos();
        }
        println!("{round},{},{}", samples[0],samples[1]);
    }
}
