//! Deterministic upper bounds on a real matrix's Euclidean operator norm.
//! No random probes or unverified eigenvalue estimates enter the certificate.
use super::{PAD, err};
use crate::{Q4Block, Result};

#[cfg(target_os = "macos")]
#[link(name = "Accelerate", kind = "framework")]
unsafe extern "C" {
    fn cblas_dgemm(
        order: i32,
        ta: i32,
        tb: i32,
        m: i32,
        n: i32,
        k: i32,
        alpha: f64,
        a: *const f64,
        lda: i32,
        b: *const f64,
        ldb: i32,
        beta: f64,
        c: *mut f64,
        ldc: i32,
    );
}

pub(super) fn product(
    a: &[f64],
    b: &[f64],
    m: usize,
    n: usize,
    k: usize,
    ta: bool,
    tb: bool,
) -> Vec<f64> {
    assert_eq!(a.len(), m * k);
    assert_eq!(b.len(), k * n);
    let mut c = vec![0.0; m * n];
    #[cfg(target_os = "macos")]
    // These are contiguous row-major arrays of the asserted dimensions. The
    // output owns distinct storage. Accelerate is an OS library, not a crate.
    unsafe {
        cblas_dgemm(
            101,
            if ta { 112 } else { 111 },
            if tb { 112 } else { 111 },
            m as i32,
            n as i32,
            k as i32,
            1.0,
            a.as_ptr(),
            if ta { m } else { k } as i32,
            b.as_ptr(),
            if tb { k } else { n } as i32,
            0.0,
            c.as_mut_ptr(),
            n as i32,
        );
    }
    #[cfg(not(target_os = "macos"))]
    for i in 0..m {
        for j in 0..n {
            for z in 0..k {
                c[i * n + j] += a[if ta { z * m + i } else { i * k + z }]
                    * b[if tb { j * k + z } else { z * n + j }];
            }
        }
    }
    c
}

fn inf(a: &[f64], n: usize) -> f64 {
    a.chunks_exact(n)
        .map(|row| row.iter().map(|x| x.abs()).sum::<f64>() * PAD)
        .fold(0.0, f64::max)
}
fn gamma64(n: usize) -> f64 {
    let nu = n as f64 * f64::EPSILON;
    nu / (1.0 - nu)
}

/// ||W||_2 <= ||(W^T W)^8||_infinity^(1/16). We propagate an absolute
/// operator-norm error through the f64 Gram and each square. Symmetric input
/// matrices make infinity norm an upper bound on their Euclidean norm.
pub(super) fn operator(w: &[Q4Block], rows: usize, k: usize) -> Result<f64> {
    let a = w
        .iter()
        .flat_map(|b| b.dequantize().map(f64::from))
        .collect::<Vec<_>>();
    let mut columns = vec![0.0; k];
    let mut rowmax = 0.0f64;
    let mut frob = 0.0;
    for row in a.chunks_exact(k) {
        rowmax = rowmax.max(row.iter().map(|v| v.abs()).sum::<f64>() * PAD);
        for (j, &v) in row.iter().enumerate() {
            columns[j] += v.abs();
        }
        frob += row.iter().map(|v| v * v).sum::<f64>() * PAD;
    }
    let cheap = (rowmax * columns.iter().copied().fold(0.0, f64::max) * PAD)
        .sqrt()
        .min((frob * PAD).sqrt());
    if cheap == 0.0 {
        return Ok(0.0);
    }
    let n = rows.min(k);
    let inner = rows.max(k);
    let mut gram = product(&a, &a, n, n, inner, k <= rows, k > rows);
    let mut norms = vec![0.0; n];
    for i in 0..rows {
        for j in 0..k {
            norms[if k <= rows { j } else { i }] += a[i * k + j].powi(2);
        }
    }
    for x in &mut norms {
        *x = (*x * PAD).sqrt() * PAD;
    }
    let mut error = gamma64(2 * inner)
        * norms.iter().sum::<f64>()
        * norms.iter().copied().fold(0.0, f64::max)
        * PAD;
    // Copying one triangle preserves the elementwise Gram error bound and
    // ensures subsequent infinity-norm bounds apply to symmetric matrices.
    for i in 0..n {
        for j in 0..i {
            gram[i * n + j] = gram[j * n + i];
        }
    }
    for _ in 0..3 {
        let mag = inf(&gram, n);
        let mut squared = product(&gram, &gram, n, n, n, false, false);
        // A uniform dot-error bound from Cauchy-Schwarz controls the copied
        // triangle too, regardless of BLAS summation order.
        let maxrow2 = gram
            .chunks_exact(n)
            .map(|r| r.iter().map(|v| v * v).sum::<f64>() * PAD)
            .fold(0.0, f64::max);
        error = (2.0 * mag * error + error * error + n as f64 * gamma64(2 * n) * maxrow2) * PAD;
        for i in 0..n {
            for j in 0..i {
                squared[i * n + j] = squared[j * n + i];
            }
        }
        gram = squared;
    }
    let bound = (inf(&gram, n) + error).powf(1.0 / 16.0) * PAD;
    if !bound.is_finite() || !cheap.is_finite() {
        return Err(err("matrix norm bound overflow"));
    }
    Ok(bound.min(cheap))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::f32_to_f16;
    #[test]
    fn signed_gram_bound_covers_rank_one_and_orthogonal_rows() {
        let mut w = vec![
            Q4Block {
                scale: f32_to_f16(1.0),
                qs: [0x99; 16]
            };
            32
        ];
        assert!(operator(&w, 32, 32).unwrap() >= 32.0);
        for (rows, k) in [(32, 64), (64, 32)] {
            let rectangular = vec![w[0].clone(); rows * k / 32];
            let norm = operator(&rectangular, rows, k).unwrap();
            let exact = ((rows * k) as f64).sqrt();
            assert!(norm >= exact && norm < exact * 1.000001);
        }
        for (i, b) in w.iter_mut().enumerate() {
            for j in 0..16 {
                let lo = if (i & j).count_ones() % 2 == 0 { 9 } else { 7 };
                let hi = if (i & (j + 16)).count_ones() % 2 == 0 {
                    9
                } else {
                    7
                };
                b.qs[j] = lo | (hi << 4);
            }
        }
        let norm = operator(&w, 32, 32).unwrap();
        assert!(norm >= 32f64.sqrt() && norm < 5.657);
    }
}
