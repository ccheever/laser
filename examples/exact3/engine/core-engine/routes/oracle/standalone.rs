extern crate alloc;
mod exact_scene {
    pub struct Entry {
        pub node: u32,
        pub outlet: u32,
        pub order: u32,
        pub modal_group: u32,
        pub column: u32,
    }
    impl Entry {
        pub fn new(
            _: u64,
            node: u32,
            outlet: u32,
            order: u32,
            _: u32,
            _: u32,
            modal_group: u32,
            column: u32,
        ) -> Self {
            Self {
                node,
                outlet,
                order,
                modal_group,
                column,
            }
        }
    }
}
