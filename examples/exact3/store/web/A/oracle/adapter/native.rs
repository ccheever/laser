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
    #[allow(unsafe_code)]
    fn apply(&self, mut sum: u32, bytes: &[u8], ieee: bool) -> u32 {
        let mut req = [0; 2];
        loop {
            let op = k::sw_a_instruction(ieee, bytes, &mut req).unwrap();
            // The token exists only after feature detection. No operand is
            // read from host memory by these register-only operations.
            #[cfg(target_arch = "x86_64")]
            unsafe {
                use core::arch::x86_64::*;
                sum = match op {
                    0 => return sum,
                    1 => _mm_crc32_u8(sum, req[1] as u8),
                    2 => _mm_crc32_u64(sum.into(), req[1]) as u32,
                    _ => unreachable!(),
                }
            }
            #[cfg(target_arch = "aarch64")]
            unsafe {
                use core::arch::aarch64::*;
                sum = match op {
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
    assert!(k::sw_a_copy(bytes, &mut out[at..]).unwrap());
    true
}

pub(crate) fn checksum(parts: &[&[u8]]) -> u32 {
    let cpu = available();
    let mut state = [0; 3];
    let mut reply = 0;
    let mut bytes = &[][..];
    let count = parts.len().try_into().unwrap();
    #[cfg(feature = "observe")]
    let mut scalar = None;
    loop {
        let op = k::sw_crc_next(&mut state, count, cpu.is_some(), bytes, reply).unwrap();
        #[cfg(feature = "observe")]
        drop(scalar.take());
        match op {
            0 => return state[2],
            1 => {
                bytes = parts[state[1] as usize];
                #[cfg(feature = "observe")]
                {
                    scalar = Some(super::scalar_span(bytes.len()));
                }
            }
            2 => {
                reply = cpu
                    .as_ref()
                    .unwrap()
                    .span_update(state[2], parts[state[1] as usize]);
            }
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
