// Invalid host calls must refuse before mutating a single output field.
include!(env!("CONTRACT_BINDINGS"));

fn main() {
    let mut marks = [3_u64; 64];
    let mut recent = [4_u64; 8];
    // Even overflow cannot suppress the row contract.
    for revision in [u64::MAX, 100] {
        assert_eq!(gs_column_mark(&mut marks, &mut recent, 64, revision),
                   Err(LaserError::ContractViolation), "column boundary");
        assert_eq!((marks, recent), ([3; 64], [4; 8]));
    }
    for (index, free, retired) in [(1, 0, 0), (0, 1, 0), (0, 0, 1)] {
        let before = GsAllocator {len: 1, free, retired, ..Default::default()};
        let mut alloc = before;
        assert_eq!(gs_allocator_despawn(&mut alloc, index, 3, false),
                   Err(LaserError::ContractViolation), "allocator boundary");
        assert_eq!(before, alloc);
    }
}
