
// SAFETY: this generated slot exclusively owns numeric state and three
// arenas. It uses process-wide allocation, retains no host pointers and
// has no thread-affine resources. Only ownership can move, never a loan.
// Keep the handle !Sync. The public Client still uses a RefCell.
unsafe impl Send for host::Session {}
