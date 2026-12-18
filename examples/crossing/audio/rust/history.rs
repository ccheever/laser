//! Allocation-free clipped sample history controls for Darwin arm64.
use core::arch::aarch64::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadSlice { pub ptr: *const u32, pub len: u32 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteSlice { pub ptr: *mut u32, pub len: u32 }

#[inline(always)]
fn capacity(c: u32) -> bool { c != 0 && c <= 65536 && c % 32 == 0 }
#[inline(always)]
fn valid_push(n: u32, c: u32, cursor: u32, limit: u32) -> bool {
    capacity(c) && n != 0 && n <= c && n % 32 == 0 && cursor < c
        && cursor % 32 == 0 && limit <= 16777216
}
#[inline(always)]
fn valid_peek(c: u32, cursor: u32, age: u32) -> bool {
    capacity(c) && cursor < c && cursor % 32 == 0 && age < c
}

/// The ABI caller supplies valid aligned disjoint buffers and a valid out pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn natural_clear(history: WriteSlice, out: *mut u32) -> u32 {
    let result = if capacity(history.len) {
        let words = unsafe { core::slice::from_raw_parts_mut(history.ptr, history.len as usize) };
        words.fill(0);
        0
    } else { u32::MAX };
    unsafe { out.write(result) };
    0
}

#[inline(always)]
fn natural_span(input: &[u32], output: &mut [u32], limit: i32) {
    for (sample, place) in input.iter().zip(output.iter_mut()) {
        *place = (*sample as i32).max(-limit).min(limit) as u32;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn natural_push(samples: ReadSlice, history: WriteSlice,
    cursor: u32, limit: u32, out: *mut u32) -> u32 {
    let result = if valid_push(samples.len, history.len, cursor, limit) {
        let input = unsafe { core::slice::from_raw_parts(samples.ptr, samples.len as usize) };
        let output = unsafe { core::slice::from_raw_parts_mut(history.ptr, history.len as usize) };
        let first_len = samples.len.min(history.len - cursor) as usize;
        if let (Some((first_input, second_input)), Some((head, tail))) =
            (input.split_at_checked(first_len), output.split_at_mut_checked(cursor as usize)) {
            natural_span(first_input, tail, limit as i32);
            natural_span(second_input, head, limit as i32);
        }
        let next = cursor + samples.len;
        if next >= history.len { next - history.len } else { next }
    } else { u32::MAX };
    unsafe { out.write(result) };
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn natural_peek(history: ReadSlice, cursor: u32,
    age: u32, out: *mut u64) -> u32 {
    let result = if valid_peek(history.len, cursor, age) {
        let words = unsafe { core::slice::from_raw_parts(history.ptr, history.len as usize) };
        let index = if cursor > age { cursor - age - 1 } else { cursor + history.len - age - 1 };
        // get also keeps the safe implementation free from a panic runtime dependency.
        match words.get(index as usize) { Some(word) => u64::from(*word), None => u64::MAX }
    } else { u64::MAX };
    unsafe { out.write(result) };
    0
}

#[inline(always)]
unsafe fn tuned_span(mut src: *const u32, mut dst: *mut u32, count: u32, lo: int32x4_t, hi: int32x4_t) {
    let end = unsafe { src.add(count as usize) };
    while src != end {
        unsafe {
            let a = vld1q_s32(src.cast());
            let b = vld1q_s32(src.add(4).cast());
            let c = vld1q_s32(src.add(8).cast());
            let d = vld1q_s32(src.add(12).cast());
            vst1q_s32(dst.cast(), vminq_s32(vmaxq_s32(a, lo), hi));
            vst1q_s32(dst.add(4).cast(), vminq_s32(vmaxq_s32(b, lo), hi));
            vst1q_s32(dst.add(8).cast(), vminq_s32(vmaxq_s32(c, lo), hi));
            vst1q_s32(dst.add(12).cast(), vminq_s32(vmaxq_s32(d, lo), hi));
            src = src.add(16);
            dst = dst.add(16);
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn tuned_clear(history: WriteSlice, out: *mut u32) -> u32 {
    let result = if capacity(history.len) {
        let mut dst = history.ptr;
        let end = unsafe { dst.add(history.len as usize) };
        let zero = unsafe { vdupq_n_u32(0) };
        while dst != end {
            unsafe {
                vst1q_u32(dst, zero);
                vst1q_u32(dst.add(4), zero);
                vst1q_u32(dst.add(8), zero);
                vst1q_u32(dst.add(12), zero);
                dst = dst.add(16);
            }
        }
        0
    } else { u32::MAX };
    unsafe { out.write(result) };
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn tuned_push(samples: ReadSlice, history: WriteSlice,
    cursor: u32, limit: u32, out: *mut u32) -> u32 {
    let result = if valid_push(samples.len, history.len, cursor, limit) {
        let first = samples.len.min(history.len - cursor);
        unsafe {
            let lo = vdupq_n_s32(-(limit as i32));
            let hi = vdupq_n_s32(limit as i32);
            tuned_span(samples.ptr, history.ptr.add(cursor as usize), first, lo, hi);
            tuned_span(samples.ptr.add(first as usize), history.ptr, samples.len - first, lo, hi);
        }
        let next = cursor + samples.len;
        if next >= history.len { next - history.len } else { next }
    } else { u32::MAX };
    unsafe { out.write(result) };
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn tuned_peek(history: ReadSlice, cursor: u32,
    age: u32, out: *mut u64) -> u32 {
    let result = if valid_peek(history.len, cursor, age) {
        let index = if cursor > age { cursor - age - 1 } else { cursor + history.len - age - 1 };
        unsafe { u64::from(history.ptr.add(index as usize).read()) }
    } else { u64::MAX };
    unsafe { out.write(result) };
    0
}
