#[test]
fn ah_session_storage_probe() {
    use super::*;
    use crate::session_loan::dispatch;
    for mode in 0..5 {
        assert!(dispatch(-1, mode, 1, 1, 1));
        assert!(!dispatch(0, mode, 1, 1, 1));
    }
    assert!(!dispatch(-1, 1, 0, 1, 1));
    assert!(!dispatch(-1, 1, 1, u64::MAX, 0));
    assert!(!dispatch(-1, 2, u64::MAX, 0, 0));
    assert!(!dispatch(-1, 3, 0, 0, 0));
    assert!(!dispatch(-1, 4, 1, 0, 0));
    let mut m = Members::default();
    let mut n = Members::default();
    assert!(m.is_empty());
    assert!(m.insert(9));
    assert!(m.contains(&9));
    assert!(!m.insert(9));
    n.insert(5);
    n.insert(9);
    assert_eq!(m.merge(&n, false).collect::<Vec<_>>(), vec![5, 9]);
    assert_eq!(m.merge(&n, true).collect::<Vec<_>>(), vec![5]);
    assert!(m.remove(&9));
    let mut labels = Labels::default();
    labels.insert(3, "שלום");
    labels.insert(0, "");
    labels.insert(3, "🚦");
    assert_eq!(labels.get(&3), Some("🚦"));
    assert_eq!(labels.get(&0), Some(""));
    assert_eq!(labels.get(&4), None);
    assert_eq!(labels.iter().count(), 2);
    let mut visits = Visits::default();
    visits.publish(&[1, 1, u64::MAX]);
    assert_eq!(&*visits, &[1, 1, u64::MAX]);
    let mut keys = Members::default();
    keys.insert(18);
    keys.insert(4);
    assert_eq!(keys.iter().collect::<Vec<_>>(), vec![4, 18]);
    keys.remove(&4);
    assert_eq!(keys.iter().collect::<Vec<_>>(), vec![18]);
    let mut children = Children::default();
    children.replace(42, &[9, 11]);
    assert_eq!(children.get(&42), Some(&[9, 11][..]));
    children.remove(&42);
    assert_eq!(children.get(&42), None);
}
