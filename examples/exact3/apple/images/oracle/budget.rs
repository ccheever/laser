// Same owner with 4096-byte text and layer budgets. A failed enqueue
// must publish no slot and preserve every previously queued value.
include!(env!("AIM_BUDGET"));
fn main() {
    let mut s = host::Session::new(1).unwrap();
    s.create(0).unwrap();
    let max = u32::MAX;
    let row = [0; 23];
    assert_eq!(s.append(0), Ok(0));
    assert_eq!(s.release(0), Ok(max));
    s.destroy(0).unwrap();
    s.create(0).unwrap();
    for i in [0, 1] {
        assert_eq!(s.enqueue(0, &row, &vec![7; 8192], &[]), Ok(max));
        assert_eq!(s.enqueue(0, &row, &[7, 6], &vec![4; 8192]), Ok(max));
        assert_eq!(s.allocated_rows(0), Ok(i));
        assert_eq!(s.pending(0), Ok(i));
        assert_eq!(s.retained(0), Ok(u64::from(i) * ((1 << 32) + 2)));
        assert_eq!(s.enqueue(0, &row, &[3, 9], &[7]), Ok(i));
    }
    let mut bytes = [0; 2];
    let mut layers = [0];
    assert_eq!(s.load(0, 0, &mut bytes, &mut layers), Ok(true));
    assert_eq!((bytes, layers), ([3, 9], [7]));
    // This low-level queue-only pop deliberately skips retirement.
    // Reject the next packet's non-front offsets before any edit.
    assert_eq!(s.pop(0), Ok(0));
    assert_eq!(s.release(0), Ok(max));
    // A single non-front offset must suffice in either arena.
    for (text, layers) in [(vec![9], vec![]), (vec![], vec![42])] {
        s.destroy(0).unwrap();
        s.create(0).unwrap();
        assert_eq!(s.enqueue(0, &row, &text, &layers), Ok(0));
        assert_eq!(s.enqueue(0, &row, &[], &[]), Ok(1));
        assert_eq!(s.pop(0), Ok(0));
        assert_eq!(s.release(0), Ok(max));
        assert_eq!(s.pending(0), Ok(1));
    }
    // Failed reuse must leave both the free slot and live neighbor intact.
    s.destroy(0).unwrap();
    s.create(0).unwrap();
    for i in 0..2 {
        assert_eq!(s.enqueue(0, &row, &[i], &[]), Ok(u32::from(i)));
    }
    assert_eq!(s.release(0), Ok(0));
    assert_eq!(s.enqueue(0, &row, &vec![7; 8192], &[]), Ok(max));
    assert_eq!(s.allocated_rows(0), Ok(2));
    assert_eq!(s.pending(0), Ok(1));
    let mut neighbor = [0];
    assert_eq!(s.load(0, 1, &mut neighbor, &mut []), Ok(true));
    assert_eq!(neighbor, [1]);
    assert_eq!(s.enqueue(0, &row, &[5], &[]), Ok(0));
    assert_eq!(s.release(0), Ok(1));
    assert_eq!(s.release(0), Ok(0));
    println!("budget checks passed");
}
