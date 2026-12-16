#[path = "qabi/queue.rs"]
mod queue;
fn main() {
    let mut q = queue::host::Session::new(2).unwrap();
    assert!(q.count(0).is_err());
    q.create(0).unwrap();
    q.create(1).unwrap();
    assert_eq!(q.base(0).unwrap(), 0);
    assert!(q.calibrate(0, (-0.0f64).to_bits()).unwrap());
    assert_eq!(q.base(0).unwrap(), (-0.0f64).to_bits());
    assert_eq!(q.base(1).unwrap(), 0);
    assert!(q.calibrate(0, 42).unwrap());
    let mut arrivals = Vec::new();
    for row in include_str!("vectors.txt")
        .lines()
        .filter(|r| r.starts_with("route "))
    {
        let fields: Vec<_> = row.split_whitespace().collect();
        let tag = fields[1].parse::<u64>().unwrap();
        assert_eq!(q.count(1).unwrap() != 0, fields[2] == "true");
        assert_eq!(
            q.push(1, &[tag, 0, 0, 0, 0, 0, 0, 0], b"").unwrap(),
            fields[3] == "true"
        );
        arrivals.push(tag);
    }
    assert!(!arrivals.is_empty());
    for tag in arrivals {
        let mut row = [0; 8];
        assert!(q.pop(1, &mut row, &mut []).unwrap());
        assert_eq!(row[0], tag);
    }
    let mut m = [2, 7, 19, 34, 1, 9, 12, 88];
    let mut verified = 0;
    for i in 0..1000 {
        m[1] = i;
        assert!(q.push(0, &m, b"kept").unwrap());
        assert_eq!(q.count(0).unwrap(), i as u32 + 1);
    }
    assert!(q.held(0, 34, 1).unwrap());
    assert_eq!(q.count(1).unwrap(), 0);
    let mut meta = [0; 8];
    for i in 0..1000 {
        assert!(!q.pop(0, &mut meta, &mut [0; 3]).unwrap());
        assert_eq!(q.size(0).unwrap(), 4);
        let mut dst = [0; 4];
        assert!(q.pop(0, &mut meta, &mut dst).unwrap());
        m[1] = i;
        assert_eq!(meta, m);
        assert_eq!(q.count(0).unwrap(), 999 - i as u32);
        assert_eq!(dst, *b"kept");
        verified += 1;
    }
    assert!(!q.held(0, 34, 1).unwrap());
    assert_eq!(q.size(0).unwrap(), 0);
    assert!(q.push(0, &m, b"drop").unwrap());
    assert!(q.cancel(0).unwrap());
    assert_eq!(q.count(0).unwrap(), 0);
    assert_eq!(q.base(0).unwrap(), 42);
    // A clock may be the first refusal, before any arrival was saved.
    assert!(q.note(0, b"first clock").unwrap());
    assert!(q.checkpoint(0, 1).unwrap());
    assert!(q.note(0, b"later post").unwrap());
    assert!(q.checkpoint(0, 2).unwrap());
    let mut early = [0; 11];
    assert_eq!(q.error_size(0).unwrap(), early.len() as u32);
    assert!(q.read_error(0, true, &mut early).unwrap());
    assert_eq!(&early, b"first clock");
    // The first failed arrival wins even if the next clock and post both fail.
    assert!(q.note(0, b"stale").unwrap());
    assert!(q.checkpoint(0, 0).unwrap());
    assert_eq!(q.error_size(0).unwrap(), 0);
    assert!(q.note(0, b"previous").unwrap());
    assert!(q.note(0, b"first").unwrap());
    assert_eq!(q.error_size(1).unwrap(), 0);
    assert!(!q.checkpoint(0, 5).unwrap());
    assert!(q.checkpoint(0, 3).unwrap());
    assert_eq!(q.error_size(0).unwrap(), 0);
    assert!(q.note(0, b"clock").unwrap());
    assert!(q.checkpoint(0, 1).unwrap());
    assert_eq!(q.error_size(0).unwrap(), 0);
    assert!(q.note(0, b"post").unwrap());
    assert!(q.checkpoint(0, 2).unwrap());
    let mut text = [0; 5];
    assert!(!q.read_error(0, true, &mut text[..4]).unwrap());
    assert_eq!(text, [0; 5]);
    assert!(q.read_error(0, false, &mut text).unwrap());
    assert_eq!(&text, b"clock");
    assert_eq!(q.error_size(0).unwrap(), 5);
    assert!(q.checkpoint(0, 4).unwrap());
    assert!(q.read_error(0, true, &mut text).unwrap());
    assert_eq!(&text, b"first");
    assert_eq!(q.error_size(0).unwrap(), 0);
    assert!(q.read_error(0, true, &mut []).unwrap());
    assert!(q.note(0, b"destroy").unwrap());
    q.destroy(0).unwrap();
    assert!(q.count(0).is_err());
    q.create(0).unwrap();
    assert_eq!(q.error_size(0).unwrap(), 0);
    assert_eq!(q.base(0).unwrap(), 0);
    assert_eq!(q.count(0).unwrap(), 0);
    q.destroy(0).unwrap();
    q.destroy(1).unwrap();
    println!("{verified}");
}
