#[path = "reload_abi/reload.rs"]
mod k;
use std::fs;

fn main() {
    let mut buf = vec![0u8; 100000];
    let mut files = 0;
    let mut comparisons = 0;
    for (duration, n) in [(8, 1), (600, 1), (600, 513), (600, 1600)] {
        let hashes = fs::read(format!("hashes-{duration}-{n}")).unwrap();
        for tick in [duration/2, duration] {
            for compact in [false, true] {
                let name = format!("save-{duration}-{n}-{tick}{}", if compact { "" } else { ".raw" });
                let saved = fs::read(&name).unwrap();
                let mut rows = vec![u32::MAX; n*9+240];
                let r = k::gc_twin_reload(&saved, &hashes, &mut rows, &mut buf).unwrap();
                assert_eq!(r, 0, "{name}");
                files += 1;
                comparisons += duration-tick+1;
            }
        }
    }
    println!("Native reloaded {files} saves and matched {comparisons} hashes");
}
