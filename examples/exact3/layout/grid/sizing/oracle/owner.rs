include!("sizing.rs");

fn main() {
    let mut s = host::Session::new(1).unwrap();
    let mut reply = [0; 5];
    let track = [0, 7, 0, 0, 0, 7, 0, 0, 7, 1, 7, 0, 0, 0];
    for round in 0..96 {
        s.create(0).unwrap();
        assert!(!s.init(0, 0, -1, 0, false, 0, 0, 100, false, 0).unwrap());
        assert!(s.init(0, -2, 0, 1, false, 0, 0, 100, false, 0).unwrap());
        assert!(s.options(0, 0, 0, 0, 0, 0).unwrap());
        assert!(!s
            .step(0, 0, &track[..13], 0, false, false, &mut reply)
            .unwrap());
        assert_eq!(s.request_line(0).unwrap(), -2);
        assert!(s.step(0, 0, &track, 0, false, false, &mut reply).unwrap());
        assert_eq!(reply[0], 1);
        assert!(!s.options(0, 0, 0, 0, 0, 0).unwrap());
        assert_eq!(s.request_line(0).unwrap(), -1);
        match round % 3 {
            0 => (), // cancel mid-initialization
            1 => {
                assert!(s.step(0, 0, &[], 0, false, true, &mut reply).unwrap());
                assert_eq!(reply[0], 0);
                assert!(!s.step(0, 0, &track, 0, false, false, &mut reply).unwrap());
            }
            _ => {
                for _ in 0..32 {
                    assert!(s.step(0, 0, &track, 0, false, false, &mut reply).unwrap());
                    if reply[0] == 3 {
                        break;
                    }
                }
                assert_eq!(reply, [3, 0, 15, 0, 0]);
                assert!(s.step(0, 0, &[], 0, false, false, &mut reply).unwrap());
                assert_eq!(reply, [3, 0, 15, 0, 0]);
                assert_eq!(s.edge(0, -1, true).unwrap(), 8);
                assert_eq!(s.edge(0, -1, false).unwrap(), 7);
            }
        }
        s.destroy(0).unwrap();
        assert!(s.request_line(0).is_err());
    }
    println!("96");
}
