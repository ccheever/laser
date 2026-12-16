// Probe the public ABI directly. The application reader rejects oversized
// capsules before gr_next, and its part page always has positive capacity.
include!("abi/gr.rs");

fn main() {
    use ffi::{gr_next, gr_part_rows, GrHeaderSpan, GrSpan, LaserError};
    let limit = 16 * 1024 * 1024;
    let mut src = vec![0; limit + 1];
    src[..8].copy_from_slice(b"EX3CAP04");
    assert_eq!(gr_next(&src[..limit], 0, false, false).unwrap().code, 0);
    assert_eq!(gr_next(&src, 0, false, false).unwrap().code, 900);

    let mut rows = [GrSpan::default()];
    let mut fields = [GrHeaderSpan::default(); 14];
    let src = &src[..15];
    let okay = gr_part_rows(src, 8, false, false, &mut rows, &mut fields).unwrap();
    assert_eq!((okay.used, okay.next), (1, 15));
    for (at, capacity, slots) in [(7, 1, 14), (16, 1, 14), (8, 0, 14), (8, 1, 13)] {
        assert_eq!(
            gr_part_rows(
                src,
                at,
                false,
                false,
                &mut rows[..capacity],
                &mut fields[..slots]
            ),
            Err(LaserError::ContractViolation)
        );
    }
}
