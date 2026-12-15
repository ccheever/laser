use super::*;
use std::fmt::Write;

fn vector(mode: u32, input: &[u32], credit: u64, left: u64, output: Option<Vec<u32>>) {
    let mut serialized = String::new();
    for x in input {
        write!(serialized, "{x:08x}").unwrap();
    }
    let mut answer = String::new();
    if let Some(words) = output {
        for x in words {
            write!(answer, "{x:08x}").unwrap();
        }
    } else {
        answer.push('-')
    }
    println!("{mode} {credit} {left} {serialized} {answer}");
}

fn flatten(path: &Path, t: Transform, device: bool, credit: usize) {
    let mut left = Allowance(credit);
    let result = if device {
        path.flatten_within(t, &mut left)
    } else {
        path.user_contours_within(t, &mut left)
    };
    vector(
        device as u32,
        &pack::path_words(path, t),
        credit as u64,
        left.0 as u64,
        result.ok().map(|cs| pack::contour_words(&cs)),
    );
}

// Intercept calls from the coverage fixture in this harness only.
fn rasterize(p: &Path, rule: FillRule, t: Transform, w: u32, h: u32) -> SparseStripMask {
    flatten(p, t, true, usize::MAX);
    exact_gpu_painter::rasterize(p, rule, t, w, h)
}

include!(concat!(env!("S"), "/coverage.rs"));

pub fn harvest() {
    fixtures();
    let id = Transform::identity();
    let far = 2f32.powi(80);
    for ps in [
        [[0., 0.], [2097152., 1048576.], [0., 32.]],
        [[-far, -far], [far, far], [-far, far]],
    ] {
        for n in 0..=5 {
            flatten(&area::polygon(&ps), id, true, n);
        }
    }
    let mut p = Path::new();
    p.move_to(0., 0.).cubic_to(1e4, 0., -1e4, 1e4, 1e4, 1e4);
    let n = p.flatten(id)[0].points.len();
    for limit in [n - 1, n] {
        flatten(&p, id, false, limit);
    }
    let mut seed = 0x9e3779b9u32;
    for _ in 0..12 {
        let mut f = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed as i32 % 256) as f32 / 16.
        };
        let mut p = Path::new();
        p.line_to(f(), f())
            .quad_to(f(), f(), f(), f())
            .close()
            .line_to(f(), f());
        flatten(&p, Transform::translate(f(), f()), true, 512);
    }
    flatten(&p, Transform::scale(f32::NAN, 1.), true, 1);
}
