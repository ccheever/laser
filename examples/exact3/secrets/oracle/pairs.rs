use exact_secrets::{check_app_name, check_name};
use std::hint::black_box;
use std::time::Instant;
#[allow(unused_imports)]
mod k {
    include!(env!("BINDING"));
}

fn main() {
    let keys = [
        "token",
        ".internal",
        "../escape",
        "auth.session",
        "a-0",
        "",
        "abc",
        "é",
    ];
    for round in 0..=8 {
        let mut ns = [0; 2];
        let mut sums = [0; 2];
        for i in [round % 2, 1 - round % 2] {
            let start = Instant::now();
            for _ in 0..10000 {
                for key in black_box(keys) {
                    let k = black_box(key);
                    let (ok, app) = if i == 0 {
                        (check_name(k).is_ok(), check_app_name(k).is_ok())
                    } else {
                        (
                            k::sec_name(k.as_bytes(), false).unwrap() == 0,
                            k::sec_name(k.as_bytes(), true).unwrap() == 0,
                        )
                    };
                    sums[i] += black_box(u32::from(ok) + 2 * u32::from(app));
                }
            }
            ns[i] = start.elapsed().as_nanos();
        }
        assert_eq!(sums, [130000, 130000]);
        if round > 0 {
            println!("{round},{},{},{}", ns[0], ns[1], sums[0]);
        }
    }
    // SAFETY: getrusage initializes the output on success.
    let mut r = std::mem::MaybeUninit::<libc::rusage>::uninit();
    assert_eq!(
        unsafe { libc::getrusage(libc::RUSAGE_SELF, r.as_mut_ptr()) },
        0
    );
    let rss = unsafe { r.assume_init() }.ru_maxrss;
    println!(
        "peak_combined_rss_kib={}",
        if cfg!(target_os = "macos") {
            rss / 1024
        } else {
            rss
        }
    );
}
