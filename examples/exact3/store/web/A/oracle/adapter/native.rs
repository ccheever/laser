use super::{Checksum, Wide};
use crate::k;

pub(crate) struct Instructions(());

pub(super) fn available() -> Option<Instructions> {
    #[cfg(target_arch = "aarch64")]
    let detected = std::arch::is_aarch64_feature_detected!("crc");
    #[cfg(target_arch = "x86_64")]
    let detected = std::arch::is_x86_feature_detected!("sse4.2");
    detected.then_some(Instructions(()))
}

pub(crate) fn crc32_instructions() -> Option<Instructions> {
    let cpu = available();
    k::sw_ieee_instructions(cfg!(target_arch = "aarch64"), cpu.is_some())
        .unwrap()
        .then_some(cpu)
        .flatten()
}

pub(super) fn for_reads() -> Wide {
    let cpu = available();
    match k::sw_a_form(1, cpu.is_some(), cfg!(test), 0).unwrap() {
        1 => Wide::new(),
        2 => Wide::Instructions(cpu.unwrap()),
        _ => unreachable!(),
    }
}

impl Instructions {
    fn apply(&self, mut sum: u32, bytes: &[u8], ieee: bool) -> u32 {
        for piece in super::windows(bytes) {
            sum = self.piece(sum, piece, ieee);
        }
        sum
    }

    #[allow(unsafe_code)]
    fn piece(&self, mut reply: u32, bytes: &[u8], ieee: bool) -> u32 {
        let mut req = [0; 3];
        loop {
            let op = k::sw_a_register(ieee, bytes, reply, &mut req).unwrap();
            let sum = req[2] as u32;
            // The token exists only after feature detection. No operand is
            // read from host memory by these register-only operations.
            #[cfg(target_arch = "x86_64")]
            unsafe {
                use core::arch::x86_64::*;
                reply = match op {
                    0 => return sum,
                    1 => _mm_crc32_u8(sum, req[1] as u8),
                    2 => _mm_crc32_u64(sum.into(), req[1]) as u32,
                    _ => unreachable!(),
                }
            }
            #[cfg(target_arch = "aarch64")]
            unsafe {
                use core::arch::aarch64::*;
                reply = match op {
                    0 => return sum,
                    1 => __crc32cb(sum, req[1] as u8),
                    2 => __crc32cd(sum, req[1]),
                    3 => __crc32b(sum, req[1] as u8),
                    4 => __crc32d(sum, req[1]),
                    _ => unreachable!(),
                }
            }
        }
    }

    pub(super) fn update(&self, sum: u32, bytes: &[u8]) -> u32 {
        self.apply(sum, bytes, false)
    }

    pub(crate) fn update_crc32(&self, sum: u32, bytes: &[u8]) -> u32 {
        self.apply(sum, bytes, true)
    }

    fn span_update(&self, raw: u32, bytes: &[u8]) -> u32 {
        #[cfg(feature = "observe")]
        let _span = crate::observe::write::span(
            crate::observe::write::Cause::Checksum,
            super::work(2, bytes.len()),
        );
        self.update(raw, bytes)
    }
}

pub(super) fn extend(sum: &mut Checksum, out: &mut Vec<u8>, bytes: &[u8]) -> bool {
    let cpu = available();
    if k::sw_a_form(2, cpu.is_some(), cfg!(test), bytes.len() as u64).unwrap() == 0 {
        return false;
    }
    sum.0 = cpu.unwrap().span_update(sum.0, bytes);
    let at = out.len();
    out.resize(at + bytes.len(), 0);
    super::copy_loan(bytes, &mut out[at..]);
    true
}

pub(crate) fn checksum(parts: &[&[u8]]) -> u32 {
    let cpu = available();
    stream(parts, false, cpu.as_ref(), 0).0
}

pub(crate) fn stream(
    parts: &[&[u8]],
    ieee: bool,
    cpu: Option<&Instructions>,
    meter: u64,
) -> (u32, u64) {
    let mut state = [0, 0, 0, meter, 0];
    let mut reply = 0;
    let mut size = 0;
    let mut piece = &[][..];
    #[cfg(feature = "observe")]
    let mut span = None;
    loop {
        let op = k::sw_a_stream(
            &mut state,
            parts.len() as u64,
            size,
            ieee,
            cpu.is_some(),
            piece,
            reply,
        )
        .unwrap();
        #[cfg(feature = "observe")]
        drop(span.take());
        if op == 0 {
            return (state[2] as u32, state[3]);
        }
        let part = parts[state[1] as usize];
        size = part.len() as u64;
        let rest = &part[state[4] as usize..];
        piece = &rest[..k::sw_a_window(rest.len() as u64).unwrap() as usize];
        #[cfg(feature = "observe")]
        if !ieee {
            span = Some(if op == 1 {
                super::scalar_span(piece.len())
            } else {
                crate::observe::write::span(
                    crate::observe::write::Cause::Checksum,
                    super::work(2, piece.len()),
                )
            });
        }
        match op {
            1 => {}
            2 => reply = cpu.unwrap().piece(state[2] as u32, piece, ieee),
            _ => unreachable!(),
        }
    }
}

pub(crate) fn checksum_by(wide: Option<&Wide>, bytes: &[u8]) -> u32 {
    #[cfg(test)]
    crate::checks::summed(wide.is_some(), bytes.len());
    let mut sum = Checksum::default();
    match wide {
        Some(w) => w.update(&mut sum, bytes),
        None => {
            let cpu = available();
            match k::sw_a_form(3, cpu.is_some(), cfg!(test), bytes.len() as u64).unwrap() {
                0 => sum.update(bytes),
                2 => sum.0 = cpu.unwrap().span_update(sum.0, bytes),
                _ => unreachable!(),
            }
        }
    }
    sum.finish()
}
