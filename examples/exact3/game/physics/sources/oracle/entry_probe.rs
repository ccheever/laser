// The regular terrain cases can have the same observable result when
// these calls return defaults. Exercise their state and return values
// directly through the generated ABI. The bridge links against stock Rust.
use super::bridge as k;
use exact_game_physics_core::Limits;

pub fn run() {
    let mut limits = Limits::default();
    limits.max_scratch_bytes = 2048;
    for used in [0, 1024, 1025] {
        let mut state = [0; 9];
        state[3] = limits.max_scratch_bytes.into();
        state[5] = used;
        let expected = limits.scratch_bytes(used, 1, 1024);
        let status = k::ps_change(&mut state).unwrap();
        assert_eq!(status == 0, expected.is_ok());
        assert_eq!(state[5], expected.unwrap_or(used));
        state[0] = 0;
        state[4] = used;
        let expected = limits.scratch_bytes(used, 4, 256);
        let status = k::ps_stage(4, &mut state).unwrap();
        assert_eq!(status == 0, expected.is_ok());
        assert_eq!(state[4], expected.unwrap_or(used));
    }
    let previous = [4, 6, 7, 8, 9];
    let current = [6, 8];
    let mut removed = [0; 5];
    let n = k::ps_omitted(&current, &previous, &mut removed).unwrap() as usize;
    let expected: Vec<_> = previous.iter().enumerate()
        .filter(|(_, id)| !current.contains(id)).map(|(i, _)| i as u32).collect();
    assert_eq!(&removed[..n], expected);
    let rows = [1, 2, 3, 11, 1, 3, 4, 5, 4, 2];
    let high = rows.chunks_exact(5).map(|row| row[3] + 1).max().unwrap();
    assert_eq!(k::ps_high(&rows, &[0; 4]).unwrap(), high);
    assert_eq!(k::ps_high(&rows, &[0, 18, 0, 1]).unwrap(), 18);
    let words = [3, 2, 3, 1, 3, 2, 4, 2, 3, 1];
    let mut unique = Vec::new();
    let mut positions = Vec::new();
    for (i, pair) in words.chunks_exact(2).enumerate() {
        if !unique.contains(&pair) {
            unique.push(pair);
            positions.push(i as u32);
        }
    }
    let mut picks = [0; 6];
    let n = k::ps_patches(&words, &mut picks).unwrap() as usize;
    assert_eq!(&picks[..n], positions);
    let frontier = [4, 5, 9, 7];
    for before in 0..=frontier.len() {
        let mut dst = [0; 4];
        let n = k::ps_reopen(&frontier, before as u32, &mut dst).unwrap() as usize;
        assert_eq!(&dst[..n], &frontier[before..]);
    }
    for used in [0, 512, 513, 2048] {
        for borrowed in 0..=used / 512 {
            assert_eq!(k::ps_release(used, borrowed).unwrap(), used - borrowed * 512);
        }
    }
    for b in [true, false] {
        for face in [0, 1, 2] {
            assert_eq!(k::ps_face_platform(b, face).unwrap(), b || face == 2);
        }
        for low in [1, u32::MAX - 2, u32::MAX - 1, u32::MAX] {
            assert_eq!(k::ps_retire(low, b).unwrap(), low < u32::MAX - 1 && b);
        }
    }
    for target in [1, 2, 3] {
        assert_eq!(k::ps_peer(1, 2, target).unwrap(), target == 1);
        assert!(!k::ps_peer(1, 1, target).unwrap());
    }
    // contact_world.rs branches for no change, replacement, material
    // update, jump, nontrivial advance, and replacement plus new material.
    for (replaced, material, jump, advance, expected) in [
        (false, false, false, false, 0), (true, false, false, false, 15),
        (false, true, false, false, 5), (false, false, true, false, 15),
        (false, false, false, true, 4), (true, true, false, false, 13),
    ] {
        assert_eq!(k::ps_wake(replaced, material, jump, advance).unwrap(), expected);
    }
}
