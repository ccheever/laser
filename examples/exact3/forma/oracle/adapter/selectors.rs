//! The next pick lives in a K-managed cursor backed by the iterator's loan.
use laser_forma as k;

pub(crate) fn subsets(n: usize, size: usize) -> impl Iterator<Item = Vec<usize>> {
    let mut pick = vec![0; n.min(size)];
    let mut first = true;
    let n = u32::try_from(n).unwrap();
    let size = u32::try_from(size).unwrap();
    std::iter::from_fn(move || {
        match k::forma_subset(n, size, first, &mut pick).unwrap() {
            1 => {
                first = false;
                Some(pick.iter().map(|&v| v as usize).collect())
            }
            0 => None,
            status => panic!("subset cursor status {status}"),
        }
    })
}
