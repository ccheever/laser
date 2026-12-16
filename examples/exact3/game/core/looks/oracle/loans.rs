// These checks run in the same process as the projection trace, first
// with the pinned game and then with each ABI control in isolation.
use exact_game_core::*;
pub fn check() {
    for n in [0, 1, 59, 60, 61, 62, 63, 64, 65, 255, 256, 4155, 4162, 9392] {
        let channel = "x".repeat(n);
        let mut bytes = (n as u32).to_le_bytes().to_vec();
        bytes.extend_from_slice(channel.as_bytes());
        bytes.extend_from_slice(&0x90ab01ffu32.to_le_bytes());
        let build = |space, raw: &[u8]| Owner::Instance {
            scope: (space, 7),
            key: raw.into(),
        };
        let a = build(1, &bytes);
        let b = build(1, &bytes);
        assert!(a == b && a < build(2, &[]));
        assert_eq!(a.ordered_ordinal(&channel), Some(0x90ab01ff));
        assert_eq!(a.ordered_ordinal("other"), None);
        assert!(a > build(1, &bytes[..bytes.len() - 1]));
        bytes.push(0);
        let c = build(1, &bytes);
        assert!(a < c);
        assert_eq!(c.ordered_ordinal(&channel), Some(0x90ab01ff));
        bytes[n + 4] = 0;
        assert!(c > build(1, &bytes));
    }
    let from = [[0.0f32; 2]; 3];
    assert!(TrackValue::is_finite(from));
    let mut invalid = from;
    invalid[2][1] = f32::NEG_INFINITY;
    assert!(!TrackValue::is_finite(invalid));
    let old = Track::constant(from).retarget(Tick(0), Phase::ZERO, [[8.0; 2]; 3], 4);
    let next = old.retarget(Tick(1), Phase::from_bits(32768), [[7.0; 2]; 3], 2);
    assert_eq!(next.value, [[3.0; 2]; 3]);
    assert_eq!(next.target, [[7.0; 2]; 3]);
    assert_eq!(next.at(Tick(2), 0.5), [[5.0; 2]; 3]);
    assert_eq!(
        old.at_seeded(Tick(1), 0.5, TrackFault::NonFiniteTarget),
        [[3.0; 2]; 3]
    );
    let colours = Track::constant([[0u8; 4]; 2]).retarget(Tick(0), Phase::ZERO, [[255; 4]; 2], 2);
    assert_eq!(colours.at(Tick(1), 0.0), [[128; 4]; 2]);
    assert_eq!(
        colours
            .retarget_seeded(
                Tick(1),
                Phase::ZERO,
                [[7; 4]; 2],
                4,
                TrackFault::FloatBoundary
            )
            .value,
        [[128; 4]; 2]
    );
}
