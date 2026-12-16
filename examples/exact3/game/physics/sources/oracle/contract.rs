// Only the ABI can make an out-of-contract call without invalidating a K test.
mod ps;
use ps::{ps_reverse, LaserError::ContractViolation, PsReverse};

fn main() {
    let mut rows = [PsReverse::default(); 2];
    rows[0].id = 19;
    assert_eq!(ps_reverse(19, &[0, 0], 0, &mut rows), Ok(1));
    assert_eq!(ps_reverse(19, &[], 0, &mut rows), Err(ContractViolation));
    assert_eq!(ps_reverse(19, &[0, 0], 0, &mut []), Err(ContractViolation));
}
