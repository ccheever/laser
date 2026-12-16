use exact_store_files as original;

macro_rules! host {
    ($m:ident) => {
        impl $m::FileInventory for Host {
            fn present(&self) -> Vec<u32> {
                vec![]
            }
        }
        impl $m::NativeNames for Host {
            type Error = ();
            type Name = u32;
            fn sync_file(&mut self, n: &u32) -> Result<(), ()> {
                self.0.push((1, *n));
                Ok(())
            }
            fn rename(&mut self, n: &u32, m: &u32) -> Result<(), ()> {
                self.0.extend([(2, *n), (2, *m)]);
                Ok(())
            }
            fn sync_parent(&mut self, n: &u32) -> Result<(), ()> {
                self.0.push((3, *n));
                Ok(())
            }
            fn unlink(&mut self, n: &u32) -> Result<(), ()> {
                self.0.push((4, *n));
                Ok(())
            }
        }
    };
}
struct Host(Vec<(u32, u32)>);
host!(original);
host!(candidate);

fn main() {
    let mut a = Host(vec![]);
    let mut b = Host(vec![]);
    probe!(
        laser_sfl_default_kept,
        original::FileInventory::kept(&a, 0),
        candidate::FileInventory::kept(&b, 0)
    );
    probe!(
        laser_sfl_step,
        (original::publish_name(&mut a, &2, &3), a.0.clone()),
        (candidate::publish_name(&mut b, &2, &3), b.0.clone())
    );
    probe!(
        laser_sfl_step,
        (original::retire_name(&mut a, &3), a.0.clone()),
        (candidate::retire_name(&mut b, &3), b.0.clone())
    );
    assert_eq!(a.0, b.0);
    probe!(
        laser_sfl_equal,
        original::Refusal::Host("a".into()) == original::Refusal::Host("a".into()),
        candidate::Refusal::Host("a".into()) == candidate::Refusal::Host("a".into())
    );
    macro_rules! refusal {
        ($m:ident,$tag:expr,$s:expr) => {{
            use $m::Refusal::*;
            match $tag {
                0 => NotFound,
                1 => ShortRead,
                2 => NoSpace,
                3 => Host($s.clone()),
                _ => AccessDenied($s.clone()),
            }
        }};
    }

    let large = "x".repeat(65535) + "界" + &"a".repeat(65536);

    for other in [
        large.clone(),
        large[..65535].to_owned(),
        large.clone() + "b",
    ] {
        assert_eq!(
            original::Refusal::Host(large.clone()) == original::Refusal::Host(other.clone()),
            candidate::Refusal::Host(large.clone()) == candidate::Refusal::Host(other)
        );
    }
    let mut rng = Generator(0x73a1);
    let mut count = 0;
    for i in 0..1_000_000 {
        let x = rng.next() % 5;
        let y = if i % 2 == 0 { x } else { rng.next() % 5 };
        let mut first = String::new();
        for _ in 0..rng.next() % 18 {
            first.push(rng.pick(&[
                '\0',
                '\u{10ffff}',
                '\u{301}',
                'é',
                '界',
                '\n',
                '\r',
                '\t',
                'a',
            ]));
        }
        let mut second = first.clone();
        if rng.next() % 2 == 0 {
            second.push((rng.next() % 128) as u8 as char);
        }
        assert_eq!(
            refusal!(original, x, first) == refusal!(original, y, second),
            refusal!(candidate, x, first) == refusal!(candidate, y, second),
            "case {i} {x} {y} {first:?} {second:?}"
        );
        count += 1;
    }
    println!("generated refusal_equality {count}");
}
