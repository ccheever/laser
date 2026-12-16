use std::hint::black_box;
mod k {
    include!("abi/gm_pacing.rs");
}

fn main() {
    let use_k = std::env::args().nth(1).unwrap() == "K";
    if std::env::args().nth(2).as_deref() == Some("handoff") {
        if use_k {
            handoff(cell::PendingLoan::replace, cell::PendingLoan::take);
        } else {
            handoff(Option::replace, Option::take);
        }
        return;
    }
    let inputs = [0x3f7fffff, 0x3f800000, 0x3fc00000, 0x40000000, 0x40000001, 0x7fc00000];
    let message = validate_latency(0.0).unwrap_err();
    let mut total = 0;
    let start = std::time::Instant::now();
    for _ in 0..200000 {
        for word in inputs {
            let bits = black_box(word);
            let x = f32::from_bits(bits);
            let result = if use_k {
                if k::gm_pacing_latency(bits).unwrap() {
                    Ok(x)
                } else {
                    Err(message.clone())
                }
            } else {
                validate_latency(x)
            };
            total += u32::from(black_box(result).is_ok());
        }
    }
    println!("{} {}", start.elapsed().as_nanos(), total);
}

// A token has the native handle's width and niche. No SDK call or
// reference counting on a real drawable is part of this measurement.
#[allow(dead_code, unused_imports)]
mod cell {
    pub mod ffi {
        pub struct SendDrawable(pub std::num::NonZeroUsize);
    }
    mod gm_pacing_store {
        include!("abi/gm_pacing_store.rs");
    }
    include!("bench_cell.rs");
}

fn handoff<T: Default>(
    replace: fn(&mut T, cell::Pending) -> Option<cell::Pending>,
    take: fn(&mut T) -> Option<cell::Pending>,
) {
    use std::sync::{Arc, Mutex};

    let slot = Arc::new(Mutex::new(T::default()));
    let mut total = 0;
    let start = std::time::Instant::now();
    for i in 0..250_000u64 {
        let update = cell::DisplayUpdate {
            serial: i,
            arrived: f64::from_bits(0x7ff8_0000_0000_0000 | i),
            target: -0.0,
            target_presentation: f64::from_bits(i),
            drawable_id: !i as usize,
        };
        let token = std::num::NonZeroUsize::new((i & 1) as usize);
        let pending = cell::Pending { drawable: token.map(cell::ffi::SendDrawable), update };
        let binding = slot.clone();
        let old = replace(&mut *binding.lock().unwrap(), black_box(pending));
        assert!(old.is_none());
        let held = black_box(take(&mut *binding.lock().unwrap()).unwrap());
        let value = held.update;
        total += u32::from(
            value.serial == update.serial && value.drawable_id == update.drawable_id
            && value.arrived.to_bits() == update.arrived.to_bits()
            && value.target.to_bits() == update.target.to_bits()
            && value.target_presentation.to_bits() == update.target_presentation.to_bits()
            && held.drawable.map(|d| d.0) == token,
        );
    }
    println!("{} {} {}", start.elapsed().as_nanos(), total, std::mem::size_of::<T>());
}
