// String allocation here only adapts K's copied result to the Rust enum.
impl<A, E, T> ActionFault<A, E, T> {
    pub fn argument(err: ValueError, action: &str, name: &str) -> Self {
        Self::from_k(err, true, action, name)
    }
    pub fn write(err: ValueError, name: &str) -> Self {
        Self::from_k(err, false, "", name)
    }
    fn from_k(err: ValueError, arg: bool, a: &str, n: &str) -> Self {
        let mut bytes = alloc::vec![0;a.len()+n.len()];
        let packed =
            core_k::core_action_export(err as u32, arg, a.as_bytes(), n.as_bytes(), &mut bytes)
                .unwrap();
        let size = (packed >> 32) as usize;
        let name =
            String::from_utf8(bytes.split_off(size).into_iter().take(n.len()).collect()).unwrap();
        match packed as u32 {
            5 => Self::ArgumentType {
                action: String::from_utf8(bytes).unwrap(),
                param: name,
            },
            6 => Self::NonFiniteValue { name },
            8 => Self::SlotType { slot: name },
            9 => Self::StringTooLong { name },
            tag => panic!("K action adapter failure {tag}"),
        }
    }
}

pub const ONE_NAN: u64 = core_k::CORE_ONE_NAN;
pub fn held_bits(n: f64) -> u64 {
    core_k::core_held_bits(n.to_bits()).unwrap()
}
