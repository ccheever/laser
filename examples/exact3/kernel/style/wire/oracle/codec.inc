use laser_style as k;
fn single(n: u64) -> f32 {
    f32::from_bits(n as u32)
}
fn lane(n: f32) -> u64 {
    n.to_bits() as u64
}
impl<'a> Reader<'a> {
    fn k_read(&mut self, op: u32, style: StyleId, auto: bool) -> Result<[u64; 7], DecodeError> {
        use DecodeError::*;
        let mut d = [0; 7];
        let src = &self.bytes[self.pos..];
        let s = &src[..src.len().min(MAX_STRING_BYTES as usize + 6)];
        let code = k::ks_wire_read(
            op,
            style.bit(),
            auto,
            crate::style::env::linked(),
            s,
            &mut d,
        )
        .unwrap();
        self.pos += d[0] as usize;
        Err(match code {
            0 | 11 => return Ok(d),
            1 => Truncated {
                needed: d[1] as usize,
                available: self.remaining(),
            },
            2 => StringTooLong(d[1] as u32),
            3 => InvalidUtf8,
            4 => InvalidLineHeight,
            5 => AutoNotAdmitted { style },
            6 => UnknownDimensionKind(d[2] as u8),
            7 => NonFinite(style),
            8 => InvalidComparison,
            9 => BadAutoI32(d[2] as u8),
            10 => BadColorValue(d[2] as u8),
            _ => unreachable!(),
        })
    }
    fn k_fields(&mut self, op: u32) -> Result<[u64; 7], DecodeError> {
        self.k_read(op, StyleId::Width, false)
    }
    fn k_text(&self, n: u64) -> &'a str {
        std::str::from_utf8(&self.bytes[self.pos - n as usize..self.pos]).unwrap()
    }
    fn k_placement(&mut self, strict: bool) -> Result<GridPlacement, DecodeError> {
        let d = self.k_fields(19)?;
        let p = GridPlacement::parse(self.k_text(d[4]));
        let left = p.as_ref().is_some_and(|p| p.start.is_valid());
        let right = p.as_ref().is_some_and(|p| p.end.is_valid());
        if !k::ks_wire_grid_accept(true, strict, p.is_some(), left, right).unwrap() {
            return Err(DecodeError::InvalidGridSpan);
        }
        Ok(p.unwrap())
    }
    fn k_color(&mut self, op: u32) -> Result<Option<ColorValue>, DecodeError> {
        let [_, _, tag, a, b, c, d] = self.k_fields(op)?;
        if matches!(tag, 3 | 4 | 6) {
            let text = self.k_text(b);
            let profiles = crate::style::profiled::wire_profiles();
            let admitted = k::ks_wire_admit_color(
                tag as u32,
                text.as_bytes(),
                &profiles,
                &mut vec![0; text.len()],
            )
            .unwrap();
            if admitted != tag as u32 {
                return Err(DecodeError::BadColorValue(tag as u8));
            }
        }
        Ok(Some(match tag {
            256 => return Ok(None),
            0 => ColorValue::Fixed(Color(a as u32)),
            1 => ColorValue::LightDark(Color(a as u32), Color(b as u32)),
            2 => ColorValue::Role(a as u8),
            3 => crate::style::roles::parse_platform(self.k_text(b))
                .ok_or(DecodeError::BadColorValue(3))?,
            4 => crate::style::wide::parse_wide(self.k_text(b))
                .ok_or(DecodeError::BadColorValue(4))?,
            5 => ColorValue::Moving([a as i16, b as i16, c as i16], d as u8),
            6 => crate::style::profiled::parse_profiled(self.k_text(b))
                .ok_or(DecodeError::BadColorValue(6))?,
            _ => unreachable!(),
        }))
    }
    pub(super) fn k_sequence(&mut self, mode: u32) -> Result<(&'a [u8], Vec<f64>), DecodeError> {
        use DecodeError::*;
        let mut d = [0; 7];
        let src = &self.bytes[self.pos..];
        // Eight bounded names, 32 frames each, up to 34 rgba pairs and
        // a piecewise easing in every frame. Less than 1 MiB beyond names.
        let s = &src[..src.len().min(8 * MAX_STRING_BYTES as usize + 1048576)];
        let mut rows = vec![0.; 128];
        let status = loop {
            let status = k::ks_wire_read_motion(mode, s, &mut d, &mut rows).unwrap();
            if status != 19 {
                break status;
            }
            rows.resize(d[2] as usize, 0.);
        };
        let end = self.pos + d[0] as usize;
        self.pos = end;
        if status == 0 {
            rows.truncate(d[2] as usize);
            return Ok((s, rows));
        }
        let byte = d[1] as u8;
        Err(match status {
            1 => Truncated {
                needed: d[1] as usize,
                available: self.remaining(),
            },
            2 => StringTooLong(d[1] as u32),
            3 => InvalidUtf8,
            13 => BadAnimation,
            14 => TooManyTransitions(byte),
            15 => UnknownTransitionProperty(byte),
            16 => UnknownEasing(byte),
            17 => UnknownStepPosition(byte),
            18 => TooManyEasingStops(byte),
            20 => InvalidTransition(super::animation::transition_error(d[1])),
            21 => InvalidAnimation(super::animation::anim_error(d[1])),
            _ => unreachable!(),
        })
    }
}
impl Writer {
    fn k_grid(&mut self, placement: bool, text: &str) {
        let mut bytes = vec![0; text.len() + 4];
        let n = k::ks_wire_grid_write(placement, text.as_bytes(), &mut bytes).unwrap();
        assert_eq!(n, bytes.len() as u64);
        self.bytes(&bytes)
    }
    fn k_append(&mut self, op: u32, tag: u32, v: [u64; 4]) {
        let mut bytes = [0; 32];
        let n = match op {
            0..=3 | 12..=17 => k::ks_wire_scalar_write(op, v[0], &mut bytes),
            _ => k::ks_wire_encode(op, tag, &v, &mut bytes),
        }
        .unwrap();
        assert_ne!(n, 0);
        self.bytes(&bytes[..n as usize]);
    }
    fn k_color(&mut self, op: u32, value: Option<ColorValue>) {
        let mut v = [0; 4];
        let mut payload = None;
        let tag = match value {
            None => 256,
            Some(ColorValue::Fixed(c)) => {
                v[0] = c.0 as u64;
                0
            }
            Some(ColorValue::LightDark(c, d)) => {
                v[0] = c.0 as u64;
                v[1] = d.0 as u64;
                1
            }
            Some(ColorValue::Role(id)) => {
                v[0] = id as u64;
                2
            }
            Some(ColorValue::Moving(c, a)) => {
                v = [
                    c[0] as u16 as u64,
                    c[1] as u16 as u64,
                    c[2] as u16 as u64,
                    a as u64,
                ];
                5
            }
            Some(ColorValue::Platform(id)) => {
                v[0] = id as u64;
                payload = crate::style::roles::platform(id).map(|v| v.text.to_string());
                3
            }
            Some(ColorValue::Wide(id)) => {
                v[0] = id as u64;
                payload = crate::style::wide::wide(id).map(|v| v.text.to_string());
                4
            }
            Some(ColorValue::Profiled(id)) => {
                v[0] = id as u64;
                payload = crate::style::profiled::profiled(id).map(|v| v.text.to_string());
                6
            }
        };
        let mut bytes = [0; 10];
        let n = k::ks_writer_color_value(op, tag, payload.is_some(), &v, &mut bytes).unwrap();
        assert_ne!(n, 0);
        self.bytes(&bytes[..n as usize]);
        if let Some(text) = payload {
            let mut buf = vec![0; text.len()];
            let n = k::ks_wire_resource(tag, v[0] as u32, 0, text.as_bytes(), &mut buf).unwrap();
            assert_eq!(n, buf.len() as u64);
            self.string(std::str::from_utf8(&buf).unwrap())
        }
    }
}
