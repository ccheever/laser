use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

#[derive(Default)]
pub(crate) struct SelectionWork([AtomicU64; 6]);
impl SelectionWork {
    fn request(&self, field: u32, amount: u64) -> [u64; 24] {
        let mut s = [0u64; 24];
        let mut r = [0u64; 6];
        let mut action = 0;
        loop {
            let op = crate::inventory::lo_inventory_selection(action, field, amount, &mut s, &r)
                .unwrap();
            if op == 0 {
                break;
            }
            action = 1;
            r = [s[1], 0, 0, s[2], s[3], 0];
            let cell = &self.0[s[2] as usize];
            match op {
                35 => r[1] = cell.load(Relaxed),
                36 => {
                    if let Err(actual) = cell.compare_exchange_weak(s[5], s[6], Relaxed, Relaxed) {
                        r[1] = actual;
                        r[2] = 1;
                    }
                }
                _ => unreachable!(),
            }
        }
        assert_eq!(s[11], 0);
        s
    }
}
macro_rules! projection {
    ($($name:ident = $i:literal),+) => {
        #[derive(Debug,Default)]
        pub struct SelectionCounts { $(pub $name:u64,)+ }
        impl SelectionWork {
            $(pub(crate) fn $name(&self,count:u64){ self.request($i,count); })+
            pub(crate) fn counts(&self)->SelectionCounts {
                let s=self.request(6,0);
                SelectionCounts { $($name:s[18+$i],)+ }
            }
        }
    }
}
projection!(
    closures = 0,
    dependency_edges = 1,
    path_checks = 2,
    steps = 3,
    cargo_input_probes = 4,
    projection_builds = 5
);
