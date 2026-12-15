mod exact_engine_cost {
    pub struct Cost {
        pub instructions: u64,
        pub ns: u64,
    }
    pub fn measured<T>(open: fn() -> T) -> (T, Cost) {
        (
            open(),
            Cost {
                instructions: std::env::var("CC_INS").unwrap().parse().unwrap(),
                ns: std::env::var("CC_NS").unwrap().parse().unwrap(),
            },
        )
    }
}
mod hello {
    pub struct Engine;
    impl Drop for Engine {
        fn drop(&mut self) {
            panic!("engine dropped during launch")
        }
    }
    pub fn open() -> Engine {
        println!("open");
        Engine
    }
}
mod report {
    use crate::exact_engine_cost;
    include!("report.inc");
}
