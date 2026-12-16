use exact_android_shell::{Input, KeySample, Phase};
use exact_game_android::*;
use exact_game_host::{HostTime, WallTime};
use std::io::Write;
pub fn answers() {
    let mut f = std::fs::File::create("contacts.bin").unwrap();
    let mut a = AndroidInputAdapter::new(1.0);
    a.set_resumed(true, HostTime(1), WallTime(1));
    a.set_window_focused(true, HostTime(2), WallTime(2));
    let mut seed = 192;
    for i in 0..768 {
        if i % 64 == 0 {
            a = AndroidInputAdapter::new(1.0);
            a.set_resumed(true, HostTime(1), WallTime(1));
            a.set_window_focused(true, HostTime(2), WallTime(2));
        }
        let v = super::random(&mut seed);
        let code = if i < 8 { 0 } else { (v % 51) as usize };
        let device = if i < 8 {
            i % 4 - 2
        } else {
            (v >> 20) as i32 % 5 - 2
        };
        let scan = if i < 8 {
            i32::MIN
        } else {
            [0, -1, i32::MAX][(v >> 10) as usize % 3]
        };
        let down = if i < 8 { i < 4 } else { (v & 1024) != 0 };
        a.on_shell_input(Input::Key(KeySample {
            device,
            scan_code: scan,
            code: KEY_TABLE[code].0,
            phase: if down { Phase::Down } else { Phase::Up },
            at_ns: i as u64,
            repeat_count: 0,
        }));
        let batch = a.drain();
        let result = match batch.as_slice() {
            [] => 0,
            [AndroidEvent::Key { down: true, .. }] => 1,
            [AndroidEvent::Key { down: false, .. }] => 2,
            _ => panic!("{i}: {batch:?}"),
        };
        f.write_all(&[code as u8, down as u8, result, a.active_holds() as u8])
            .unwrap();
        f.write_all(&device.to_le_bytes()).unwrap();
        f.write_all(&scan.to_le_bytes()).unwrap();
    }
}
