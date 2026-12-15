// Run the same private calls against the pinned modules and the K adapter.
use super::*;
use exact_gpu_painter::Allowance;

#[test]
fn separate_stored_start() {
    let a = [0., 0.];
    let b = [3., 4.];
    let stored = Piece::Line([[2., 4.], b]);
    let mut m = Measured::default();
    let mut meter = Meter::new(Allowance(9));
    assert!(m.push([a, b, b, b], stored, 0.5, &mut meter).unwrap());
    assert_eq!(m.length(), 5.);
    assert_eq!(meter.left.0, 1);
    assert!(!m.push([b; 4], stored, 0.5, &mut meter).unwrap());
    assert_eq!(meter.left.0, 0);
    assert_eq!(meter.work, 2);
    let mut w = m.walk([0.; 2]);
    assert!(w.piece(0, &mut meter).is_err());
    let mut paid = Meter::new(Allowance(1));
    let p = w.piece(u32::MAX, &mut paid).unwrap();
    assert_eq!(p.at(0.), [2., 4.]);
    assert_eq!(paid.left.0, 0);
    assert_eq!(w.piece(0, &mut paid).unwrap().at(1.), [3., 4.]);
}

#[test]
fn no_chord_has_no_position() {
    let mut meter = Meter::new(Allowance(0));
    let m = Measured::default();
    assert_eq!(m.length(), 0.);
    assert!(m.walk([0.; 2]).locate(0., &mut meter).unwrap().is_none());
    assert_eq!(meter.work, 0);
}

#[test]
#[should_panic(expected = "a chord's piece")]
fn empty_piece_panics_before_exhaustion() {
    let mut meter = Meter::new(Allowance(0));
    let m = Measured::default();
    let _ = m.walk([0.; 2]).piece(0, &mut meter);
}

#[test]
fn reversed_and_empty_segments() {
    let m = Measured::default();
    let mut meter = Meter::new(Allowance(0));
    for (a, b) in [(1., 0.), (0., 0.)] {
        let v = m
            .walk([0.; 2])
            .segment(a, b, Transform::identity(), &mut meter)
            .unwrap();
        assert!(v.is_empty());
    }
    assert_eq!(meter.work, 0);
}
