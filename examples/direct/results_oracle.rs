//! Independent arithmetic and failure oracle for the physical result map.
#[allow(dead_code)]
mod results;
use results::{Ends, Fields, LaserSlice, Parts, Six};

fn wrong() {
    let sentinel = Parts {
        width: 5,
        shape: 6,
        opcode: 7,
    };
    let mut p = sentinel;
    let mut width = u64::MAX;
    unsafe {
        assert_eq!(results::laser_decode(0xab32, &mut p), 4);
        assert_eq!(results::laser_only_width(0xab32, &mut width), 4);
    }
    assert_eq!(p, sentinel);
    assert_eq!(width, u64::MAX);
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("wrong") {
        return wrong();
    }
    for low in 0..=65535 {
        for x in [low, !65535 | low] {
            let width = low % 16;
            let shape = (low / 16) % 16;
            let opcode = low / 256;
            assert_eq!(
                results::decode(x).unwrap(),
                Parts {
                    width,
                    shape,
                    opcode
                }
            );
            assert_eq!(results::late(x).unwrap(), Fields { shape, opcode });
            assert_eq!(results::only_width(x).unwrap(), width);
        }
        let a = low.wrapping_mul(0x9e3779b97f4a7c15);
        let (b, c, d, e, f) = (a.rotate_left(33), !a, low, !low, a ^ 0xbeef);
        let p = a.wrapping_sub(b);
        assert_eq!(
            results::mixed(a, b, c, d, e, f).unwrap(),
            Fields {
                shape: p ^ d.wrapping_mul(e),
                opcode: c.wrapping_add(f).wrapping_sub(a)
            }
        );
        let s = e.wrapping_sub(p);
        assert_eq!(
            results::pressure(a, b, c, d, e, f).unwrap(),
            Six {
                p,
                q: c.wrapping_add(a),
                r: d ^ a,
                s,
                t: f.wrapping_mul(s),
                u: a
            }
        );
    }
    let bytes: [u8; 272] = std::array::from_fn(|i| i.wrapping_mul(17) as u8);
    for data in bytes.windows(16) {
        assert_eq!(
            results::ends(data).unwrap(),
            Ends {
                words: u64::from(data[0]),
                last: u64::from(data[15])
            }
        );
    }
    let sentinel = Ends {
        words: 257,
        last: 258,
    };
    for len in 0..16 {
        let mut pair = sentinel;
        let data = LaserSlice {
            ptr: bytes.as_ptr(),
            len,
        };
        assert_eq!(unsafe { results::laser_ends(data, &mut pair) }, 1);
        assert_eq!(pair, sentinel);
    }
}
