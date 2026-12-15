use super::*;
use core::fmt;
use plan_semantics_k::ffi as k;
include!("labels.rs");

pub(super) fn display(error: &PlanError, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let (w, [a, b, c]) = project_error(error);
    let print = |dst: &mut [u8]| {
        k::plan_semantics_display(&w, a.as_bytes(), b.as_bytes(), c.as_bytes(), dst)
            .map_err(|_| fmt::Error)
    };
    let mut local = [0; 128];
    let mut large;
    let n = print(&mut local)?;
    if n == u32::MAX {
        return Err(fmt::Error);
    }
    let bytes = if n as usize > local.len() {
        large = vec![0; n as usize];
        if print(&mut large)? != n {
            return Err(fmt::Error);
        }
        large.as_slice()
    } else {
        &local[..n as usize]
    };
    f.write_str(core::str::from_utf8(bytes).map_err(|_| fmt::Error)?)
}

pub(super) fn icon(f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let mut dst = [0; 32];
    let n = k::plan_semantics_icon_debug(&mut dst).map_err(|_| fmt::Error)? as usize;
    f.write_str(core::str::from_utf8(dst.get(..n).ok_or(fmt::Error)?).map_err(|_| fmt::Error)?)
}

pub(super) fn at(code: CodeError, table: &'static str, row: u32, field: &'static str) -> PlanError {
    use CodeError::*;
    let (tag, pc, name, value) = code_words(&code);
    let labels = [table, field, name];
    let mut out = [0; 8];
    assert!(k::plan_semantics_at(tag, row, pc as u64, value, &mut out).unwrap());
    let [15, t, r, f, kind, pc, n, v] = out else {
        unreachable!()
    };
    let pc = pc as usize;
    let error = match kind {
        1 => Empty,
        2 => Truncated { pc },
        3 => UnknownOpcode { pc, byte: v as u8 },
        4 => NonFinite { pc },
        5 => BadIndex {
            pc,
            table: labels[n as usize],
            index: v as u32,
        },
        6 => BadEnum {
            pc,
            name: labels[n as usize],
            value: v as u8,
        },
        7 => NoReturn,
        8 => BadJump {
            pc,
            target: v as u32,
        },
        _ => unreachable!(),
    };
    PlanError::BadCode {
        table: labels[t as usize],
        row: r as u32,
        field: labels[f as usize],
        error,
    }
}
