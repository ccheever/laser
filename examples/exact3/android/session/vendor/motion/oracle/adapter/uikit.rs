//! Presentation of the K UIKit ABI in the stock Rust types.
use crate::spring::{SpringConfig, SpringError, SpringSample};
use laser_motion as k;

// DECLARATIONS

fn decode(status: u32, row: [f64; 7]) -> Result<Resolved, UikitError> {
    use UikitError::*;
    match status {
        0 => Ok(Resolved {
            config: SpringConfig {
                stiffness: row[0],
                damping: row[1],
                mass: row[2],
            },
            velocity: row[3],
            end: (row[5] == 4.).then_some(row[4]),
            branch: match row[6] as u32 {
                0 => Branch::Textbook,
                1 => Branch::Overdamped,
                _ => unreachable!(),
            },
        }),
        1 => Err(NonFinite),
        2 => Err(Duration),
        3 => Err(Ratio),
        4 => Err(Bounce),
        5 => Err(NoRoot),
        6 => Err(EndTooLate),
        7..=13 => Err(Coefficients(crate::spring::decode_error(status - 6))),
        _ => unreachable!(),
    }
}

/// Evaluate the residual at W.
pub fn residual(w: f64, zeta: f64, u: f64) -> f64 {
    k::motion_uikit_residual(w, zeta, u).unwrap()
}
/// Resolve dimensionless frequency.
pub fn duration_w(zeta: f64, u: f64) -> f64 {
    k::motion_uikit_duration_w(zeta, u).unwrap()
}
/// Test whether the iteration found an acceptable root.
pub fn is_root(w: f64, zeta: f64, u: f64) -> bool {
    k::motion_uikit_is_root(w, zeta, u).unwrap()
}
/// Test the empirical velocity band.
pub fn in_band(zeta: f64, u: f64) -> bool {
    k::motion_uikit_in_band(zeta, u).unwrap()
}
/// Resolve a duration spring.
pub fn duration(d: f64, zeta: f64, velocity: f64) -> Result<Resolved, UikitError> {
    let mut row = [0.; 7];
    decode(
        k::motion_uikit_duration(d, zeta, velocity, &mut row).unwrap(),
        row,
    )
}
/// Resolve a bounce spring.
pub fn bounce(d: f64, b: f64, velocity: f64) -> Result<Resolved, UikitError> {
    let mut row = [0.; 7];
    decode(
        k::motion_uikit_bounce(d, b, velocity, &mut row).unwrap(),
        row,
    )
}
/// Resolve a response spring.
pub fn response(r: f64, zeta: f64, velocity: f64) -> Result<Resolved, UikitError> {
    let mut row = [0.; 7];
    decode(
        k::motion_uikit_response(r, zeta, velocity, &mut row).unwrap(),
        row,
    )
}
/// Underdamped end time.
pub fn core_animation_settle(config: &SpringConfig, velocity: f64) -> f64 {
    k::motion_uikit_core_animation_settle(&config.to_k(), velocity).unwrap()
}
/// Critical end time.
pub fn critical_settle(omega: f64, velocity: f64) -> f64 {
    k::motion_uikit_critical_settle(omega, velocity).unwrap()
}
/// Sample a resolved spring.
pub fn sample(
    config: &SpringConfig,
    branch: Branch,
    displacement: f64,
    velocity: f64,
    elapsed: f64,
) -> SpringSample {
    let k::MotionSpringSample {
        displacement,
        velocity,
    } = k::motion_uikit_sample(
        &config.to_k(),
        branch as u32,
        displacement,
        velocity,
        elapsed,
    )
    .unwrap();
    SpringSample {
        displacement,
        velocity,
    }
}
