use crate as exact_kernel_style_path;
use laser_style as laser_style_record;
include!("error_input.inc");

impl From<StyleDomainError> for DecodeError {
    fn from(error: StyleDomainError) -> Self {
        let (packed, _) = ks_pack_styledomainerror(&error);
        let reply = laser_style::ks_decode_error_from_style_domain_error(&packed).unwrap();
        assert_eq!(reply.domain, 2);
        let row = || StyleId::from_bit(reply.row).unwrap();
        match reply.tag {
            1 => Self::InvalidLineHeight,
            34 => {
                let StyleDomainError::InvalidAnimation(e) = error else {
                    unreachable!()
                };
                Self::InvalidAnimation(e)
            }
            48 => Self::AutoNotAdmitted { style: row() },
            49 => Self::PercentNotAdmitted { style: row() },
            53 => Self::TooManyTracks(usize::try_from(reply.needed).unwrap()),
            54 => Self::InvalidGridTrack,
            56 => Self::InvalidGridSpan,
            62 => {
                let StyleDomainError::InvalidTransition(e) = error else {
                    unreachable!()
                };
                Self::InvalidTransition(e)
            }
            71 => Self::NonFinite(row()),
            tag => panic!("unexpected decode error {tag}"),
        }
    }
}

fn ks_show(
    (error, text): (laser_style::KsError, &'static str),
    f: &mut fmt::Formatter<'_>,
) -> fmt::Result {
    let mut dst = vec![0; 32];
    loop {
        let n = laser_style::ks_error_format(&error, text.as_bytes(), true, &mut dst).unwrap();
        if n == -1 {
            return Err(fmt::Error);
        }
        if n < 0 {
            dst.resize((-2 - n) as usize, 0);
        } else {
            return f.write_str(std::str::from_utf8(&dst[..n as usize]).unwrap());
        }
    }
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        ks_show(ks_pack_decodeerror(self), f)
    }
}
impl fmt::Display for StyleValueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        ks_show(ks_pack_stylevalueerror(self), f)
    }
}

// K emits the variant, field order, indentation and static payloads.
// Primitive numbers share the original Formatter, including its hex mode.
fn ks_debug(
    (error, text): (laser_style::KsError, &'static str),
    f: &mut fmt::Formatter<'_>,
) -> fmt::Result {
    let mut scratch = [0; 128];
    let mut dst = [0; 256];
    let (mut scratch_space, mut dst_space) = (Vec::new(), Vec::new());
    let bytes = loop {
        let temp: &mut [u8] = if scratch_space.is_empty() {
            &mut scratch
        } else {
            &mut scratch_space
        };
        let output: &mut [u8] = if dst_space.is_empty() {
            &mut dst
        } else {
            &mut dst_space
        };
        let n =
            laser_style::ks_error_debug(&error, text.as_bytes(), f.alternate(), true, temp, output)
                .unwrap();
        if n == -1 {
            return Err(fmt::Error);
        }
        if n >= (1i64 << 32) {
            scratch_space.resize((n - (1i64 << 32)) as usize, 0);
        } else if n < 0 {
            dst_space.resize((-2 - n) as usize, 0);
        } else {
            break &output[..n as usize];
        }
    };
    let mut start = 0;
    for (at, &op) in bytes.iter().enumerate() {
        if !(1..=3).contains(&op) {
            continue;
        }
        f.write_str(std::str::from_utf8(&bytes[start..at]).unwrap())?;
        match op {
            1 => fmt::Debug::fmt(&error.needed, f)?,
            2 => fmt::Debug::fmt(&error.available, f)?,
            3 => fmt::Debug::fmt(&error.row, f)?,
            _ => unreachable!(),
        }
        start = at + 1;
    }
    f.write_str(std::str::from_utf8(&bytes[start..]).unwrap())
}
macro_rules! ks_error_traits {
    ($ty:ty, $pack:ident) => {
        impl fmt::Debug for $ty {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                ks_debug($pack(self), f)
            }
        }
        impl PartialEq for $ty {
            fn eq(&self, other: &Self) -> bool {
                let (left, a) = $pack(self);
                let (right, b) = $pack(other);
                laser_style::ks_error_equal(&left, &right, a.as_bytes(), b.as_bytes()).unwrap()
            }
        }
        impl Eq for $ty {}
    };
}
ks_error_traits!(StyleDomainError, ks_pack_styledomainerror);
ks_error_traits!(DecodeError, ks_pack_decodeerror);
ks_error_traits!(StyleValueError, ks_pack_stylevalueerror);
