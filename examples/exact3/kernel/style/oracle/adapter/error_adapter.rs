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
                let StyleDomainError::InvalidAnimation(e) = error else { unreachable!() };
                Self::InvalidAnimation(e)
            }
            48 => Self::AutoNotAdmitted { style: row() },
            49 => Self::PercentNotAdmitted { style: row() },
            53 => Self::TooManyTracks(usize::try_from(reply.needed).unwrap()),
            54 => Self::InvalidGridTrack,
            56 => Self::InvalidGridSpan,
            62 => {
                let StyleDomainError::InvalidTransition(e) = error else { unreachable!() };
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
