// The same snapshot is still published on an empty edit. Malformed
// lengths must trap at the exported contract before a single write.
fn main() {
    let mut ids = [7];
    let mut tags = [7];
    let mut bits = [7];
    for oldtags in [&[][..], &[0][..]] {
        let result = ks_roles_apply(
            &[65537],
            oldtags,
            &[0x1234],
            &[],
            false,
            &mut ids,
            &mut tags,
            &mut bits,
            &mut [0],
            &mut [0],
            &mut [0],
            &mut [0],
            &mut [0],
            &mut [0],
        );
        if oldtags.is_empty() {
            assert!(result.is_err());
            assert_eq!((ids, tags, bits), ([7], [7], [7]));
        } else {
            let state = result.unwrap();
            assert_eq!((state.first, state.count), (0, 1));
            assert_eq!((ids, tags, bits), ([1], [0], [0x1234]));
        }
    }
}
