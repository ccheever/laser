//! Spring ABI representation and result conversion.
use laser_motion as k;

// DECLARATIONS

impl Default for SpringConfig {
    fn default() -> Self {
        let k::MotionSpringConfig {
            stiffness,
            damping,
            mass,
        } = k::motion_spring_config_default().unwrap();
        Self {
            stiffness,
            damping,
            mass,
        }
    }
}

impl std::fmt::Display for SpringError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let code = encode_error(self);
        let mut text = [0u8; 192];
        let n = k::motion_spring_error_fmt(code, &mut text).unwrap();
        assert_eq!(n.status, 0);
        f.write_str(std::str::from_utf8(&text[..n.end as usize]).unwrap())
    }
}

impl SpringSample {
    /// Below the rest threshold on both axes.
    pub fn at_rest(self) -> bool {
        let Self {
            displacement,
            velocity,
        } = self;
        k::motion_spring_sample_at_rest(k::MotionSpringSample {
            displacement,
            velocity,
        })
        .unwrap()
    }
}

impl SpringConfig {
    pub(crate) fn to_k(self) -> k::MotionSpringConfig {
        let Self {
            stiffness,
            damping,
            mass,
        } = self;
        k::MotionSpringConfig {
            stiffness,
            damping,
            mass,
        }
    }

    /// Check the parameters and range.
    pub fn validate(&self) -> Result<(), SpringError> {
        let code = k::motion_spring_config_validate(&self.to_k()).unwrap();
        if code == 0 {
            Ok(())
        } else {
            Err(decode_error(code))
        }
    }

    /// Whether all coefficients are finite.
    pub fn is_finite(&self) -> bool {
        k::motion_spring_config_is_finite(&self.to_k()).unwrap()
    }

    /// Sample at elapsed seconds.
    pub fn sample(&self, displacement: f64, velocity: f64, elapsed: f64) -> SpringSample {
        let k::MotionSpringSample {
            displacement,
            velocity,
        } = k::motion_spring_config_sample(&self.to_k(), displacement, velocity, elapsed).unwrap();
        SpringSample {
            displacement,
            velocity,
        }
    }

    /// First rest on the sampling grid.
    pub fn settle_time(&self, displacement: f64, velocity: f64) -> f64 {
        k::motion_spring_config_settle_time(&self.to_k(), displacement, velocity).unwrap()
    }

    /// Return the CSS stop list.
    pub fn easing(&self) -> (f64, crate::Easing) {
        let mut buf = [0.; 4803];
        let count = k::motion_spring_config_easing(&self.to_k(), &mut buf).unwrap();
        let stops = pairs(&buf, count)
            .map(|(input, output)| crate::LinearStop { input, output })
            .collect();
        (buf[0], crate::Easing::PiecewiseLinear(stops))
    }
}

fn pairs(buf: &[f64], count: i32) -> impl Iterator<Item = (f64, f64)> + '_ {
    let n = usize::try_from(count).unwrap();
    buf[1..1 + 2 * n].chunks_exact(2).map(|p| (p[0], p[1]))
}

/// Return the K-sampled duration and each ordered pair as a keyframe.
pub fn keyframes(config: &SpringConfig, from: f64, velocity: f64, to: f64) -> (f64, Vec<Keyframe>) {
    let mut buf = [0.; 4803];
    let count = k::motion_spring_keyframes(&config.to_k(), from, velocity, to, &mut buf).unwrap();
    let frames = pairs(&buf, count)
        .map(|(offset, value)| Keyframe { offset, value })
        .collect();
    (buf[0], frames)
}

pub(crate) fn decode_error(code: u32) -> SpringError {
    use SpringError::*;
    let errors = [
        NonFinite("stiffness"),
        NonFinite("damping"),
        NonFinite("mass"),
        NonPositiveStiffness,
        NegativeDamping,
        NonPositiveMass,
        OutOfRange,
    ];
    errors[code as usize - 1]
}

pub(crate) fn encode_error(error: &SpringError) -> u32 {
    match error {
        SpringError::NonFinite("stiffness") => 1,
        SpringError::NonFinite("damping") => 2,
        SpringError::NonFinite(_) => 3,
        SpringError::NonPositiveStiffness => 4,
        SpringError::NegativeDamping => 5,
        SpringError::NonPositiveMass => 6,
        SpringError::OutOfRange => 7,
    }
}
