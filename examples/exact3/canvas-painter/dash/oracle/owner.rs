include!(env!("DASH_ABI"));

fn main() {
    let mut line = [0u64; 22];
    line[0] = 1;
    line[1] = 100;
    line[7] = 1f64.to_bits();
    line[10] = 1f64.to_bits();
    line[13] = 2;
    line[18] = 1;
    line[19] = 4f32.to_bits().into();
    let input = [2., 2.].map(f64::to_bits);
    let mut s = host::Session::new(1).unwrap();
    s.create(0).unwrap();
    let mut trace = [100, 0, 0, 0];
    assert_eq!(s.cut(0, &line, &mut trace).unwrap(), 3);
    assert_eq!(s.accept(0, &input).unwrap(), 2);
    assert_eq!(s.accept(0, &input).unwrap(), 3);
    assert_eq!(s.cut(0, &line[..7], &mut trace).unwrap(), 3);
    assert_eq!(s.cut(0, &line[..21], &mut trace).unwrap(), 3);
    assert_eq!(s.cut(0, &line, &mut trace[..3]).unwrap(), 3);
    assert_eq!(trace, [100, 0, 0, 0]);
    assert_eq!(s.cut(0, &line, &mut trace).unwrap(), 0);
    assert_eq!(s.size(0).unwrap(), 6);
    let mut short = [42; 5];
    assert!(!s.read(0, &mut short).unwrap());
    assert_eq!(short, [42; 5]);
    let mut words = [0; 6];
    assert!(s.read(0, &mut words).unwrap());
    assert_eq!(words, [0, 81, 2, 0, 0, 2f32.to_bits().into()]);
    assert!(!s.read(0, &mut words).unwrap());
    assert_eq!(s.size(0).unwrap(), 0);
    for credit in [100, 16, 100, 0, 100] {
        trace = [credit, 0, 0, 0];
        line[1] = credit;
        let result = s.cut(0, &line, &mut trace).unwrap();
        if credit == 100 {
            assert_eq!(result, 0);
            assert_eq!(trace, [81, 9, 1, 2]);
            assert_eq!(s.size(0).unwrap(), 6);
        } else {
            assert_eq!(result, 2);
            assert_eq!(s.size(0).unwrap(), 0);
            assert!(!s.read(0, &mut words).unwrap());
        }
    }
    s.destroy(0).unwrap();
    assert!(s.size(0).is_err());
    for (pattern, code) in [(vec![1.], 0), (vec![0., 0.], 1)] {
        s.create(0).unwrap();
        assert_eq!(
            s.accept(
                0,
                &pattern.into_iter().map(f64::to_bits).collect::<Vec<_>>()
            )
            .unwrap(),
            code
        );
        assert_eq!(s.cut(0, &line, &mut trace).unwrap(), 3);
        s.destroy(0).unwrap();
    }
    println!("owner sequence passed");
}
