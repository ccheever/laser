use gd_tracks::ffi::*;
fn main() {
    let mut checked = 0;
    macro_rules! guard {
        ($got:expr, $expected:expr) => {{
            assert_eq!($got, $expected);
            checked += 1;
        }};
    }
    let z = GdWide::default();
    let w = GdWide { lo: 1, hi: 0 };
    guard!(gd_share(5, w, z), Ok(0));
    guard!(gd_share(1 << 32, w, z), Err(LaserError::ContractViolation));
    guard!(
        gd_share(1, GdWide { lo: 0, hi: 1 }, z),
        Err(LaserError::ContractViolation)
    );
    guard!(
        gd_share(
            i32::MAX as i64,
            GdWide {
                lo: i64::MAX as u64,
                hi: 0
            },
            z
        ),
        Ok(0)
    );
    guard!(
        gd_share(1, GdWide { lo: 1 << 63, hi: 0 }, z),
        Err(LaserError::ContractViolation)
    );
    guard!(
        gd_share(
            1,
            GdWide {
                lo: u64::MAX,
                hi: -1
            },
            z
        ),
        Ok(0)
    );
    guard!(
        gd_track_select_wide(-1, 0, false, i64::MAX as u64),
        Ok(i64::MAX as u64 - 1)
    );
    guard!(
        gd_track_select_wide(-1, 0, false, 1 << 63),
        Err(LaserError::ContractViolation)
    );
    guard!(
        gd_track_select(-1, 0, false, u32::MAX - 1),
        Ok(u32::MAX - 2)
    );
    guard!(
        gd_track_select(-1, 0, false, u32::MAX),
        Err(LaserError::ContractViolation)
    );
    println!("{checked}");
}
