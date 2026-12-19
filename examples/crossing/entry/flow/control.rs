//! @ref LLP 0049.017.013.002#assessment
#[repr(C)]
pub struct Edit {
    pub ptr: *mut u32,
    pub len: u32,
}

#[inline(always)]
pub fn brighten(row: &mut [u32], bias: u32) -> u32 {
    for x in row {
        *x = x.wrapping_add(bias);
    }
    bias
}

#[inline(always)]
pub fn sweep(row: &mut [u32], mut sum: u32) -> u32 {
    for _ in 0..6 {
        for x in &mut *row {
            sum = sum.wrapping_add(*x);
            *x = sum;
        }
    }
    sum
}

#[cfg(external_control)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_brighten(x: Edit, bias: u32, out: *mut u32) -> u32 {
    unsafe {
        out.write(brighten(
            std::slice::from_raw_parts_mut(x.ptr, x.len as usize),
            bias,
        ))
    };
    0
}
#[cfg(external_control)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_sweep(x: Edit, seed: u32, out: *mut u32) -> u32 {
    unsafe {
        out.write(sweep(
            std::slice::from_raw_parts_mut(x.ptr, x.len as usize),
            seed,
        ))
    };
    0
}

#[inline(always)]
pub fn scan<const UNROLL: bool>(row: &mut [u32], mut sum: u32) -> u32 {
    if !UNROLL {
        return sweep(row, sum);
    }
    for _ in 0..6 {
        let (blocks, rest) = row.as_chunks_mut::<9>();
        for block in blocks {
            for x in block {
                sum = sum.wrapping_add(*x);
                *x = sum;
            }
        }
        for x in rest {
            sum = sum.wrapping_add(*x);
            *x = sum;
        }
    }
    sum
}
