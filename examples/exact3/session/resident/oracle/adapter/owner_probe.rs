fn main() {
    let mut index = host::Session::new(1).unwrap();
    index.create(0).unwrap();
    assert_eq!(index.put(0, 100).unwrap(), 0x100000001);
    assert_eq!(index.put(0, 5).unwrap(), 0x100000002);
    assert_eq!(index.put(0, 5).unwrap(), 2);
    assert_eq!(index.size(0).unwrap(), 2);
    assert_eq!(index.slot(0, 0).unwrap(), 2);
    assert_eq!(index.key(0, 0).unwrap(), 5);
    assert_eq!(index.lookup(0, 100).unwrap(), 1);
    assert_eq!(index.erase(0, 100).unwrap(), 1);
    assert_eq!(index.put(0, 200).unwrap(), 0x100000001);
    let mut keys = [0;2];
    assert!(index.keys(0, &mut keys).unwrap());
    assert_eq!(keys, [5,200]);
    let mut removed = [0;2];
    assert_eq!(index.retain(0, &[5], &mut removed).unwrap(), 1);
    assert_eq!(removed[0], 1);
    assert!(index.clear(0).unwrap());
    assert_eq!(index.size(0).unwrap(), 0);
    assert!(index.append(0, &[3,2,3]).unwrap());
    assert_eq!(index.queued(0).unwrap(), 3);
    let mut out=[0;3];
    assert!(index.drain(0, &mut out).unwrap());
    assert_eq!(out,[3,2,3]);
    index.destroy(0).unwrap();
}
