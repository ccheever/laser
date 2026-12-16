mod dispatch {
    use super::{IndexFormat,index_bytes};
    #[derive(Clone,Copy)]
    struct Handle { index: u32 }
    enum Command {
        SetIndexBuffer((),IndexFormat,(),u64),
        DrawIndexedIndirect(Handle,u64),
        Other,
    }
    struct Resources;
    impl Resources {
        fn buffer(&self, i: u32) -> u32 { i }
    }
    #[derive(Default)]
    struct Log {
        source: u32, offset: usize, dst: u32, limit: u32, dispatched: bool,
    }
    type Encoder = std::cell::RefCell<Log>;
    mod ffi {
        use super::*;
        pub fn compute_set_buffer(e: &Encoder, slot: usize, source: u32, offset: usize) {
            assert_eq!(slot,0);
            e.borrow_mut().source=source;
            e.borrow_mut().offset=offset;
        }
        pub fn compute_set_bytes(e: &Encoder, slot: usize, p: &ClampParams) {
            assert_eq!(slot,2);
            e.borrow_mut().dst=p.dst_index;
            e.borrow_mut().limit=p.max_indices;
        }
        pub fn dispatch(e: &Encoder, g: [u32;3], w: [u32;3]) {
            assert_eq!((g,w),([1;3],[1;3]));
            e.borrow_mut().dispatched=true;
        }
    }
    pub fn run() {
        use Command::*;
        let mut cmds = vec![Other, DrawIndexedIndirect(Handle{index:0}, u64::MAX)];
        for (wide, n) in [(false,6),(true,7),(true,u64::MAX),(false,0)] {
            cmds.push(SetIndexBuffer((), if wide {IndexFormat::Uint32} else {IndexFormat::Uint16}, (), n));
            cmds.push(Other);
            cmds.push(DrawIndexedIndirect(Handle{index:u32::MAX}, 4));
            cmds.push(DrawIndexedIndirect(Handle{index:3}, 40));
        }
        let commands = &cmds;
        let r = Resources;
        let enc = Encoder::default();
        // INSERT LOOP
    }
}
