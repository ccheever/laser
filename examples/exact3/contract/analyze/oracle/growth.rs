#[path = "adapter/growth.rs"]
mod growth;
use growth::next_loan;

#[test]
fn growth_at_slice_boundary() {
    assert_eq!(next_loan(26), Some(52));
    assert_eq!(next_loan(0x7fff_ffff), Some(0xffff_fffe));
    assert_eq!(next_loan(0x8000_0000), Some(0xffff_ffff));
    assert_eq!(next_loan(0xffff_fffe), Some(0xffff_ffff));
    assert_eq!(next_loan(0xffff_ffff), None);
}
