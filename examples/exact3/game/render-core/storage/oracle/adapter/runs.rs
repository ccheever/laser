// Rust stores the borrowed packed prefix. Only K changes it.
#[derive(Default)]
pub(crate) struct Slots {
    one: Runs,
    pub many: Option<Box<Many>>,
    #[cfg(debug_assertions)]
    scan: bool,
    #[cfg(debug_assertions)]
    steps: u64,
    #[cfg(debug_assertions)]
    pub converted: u64,
    #[cfg(all(test, debug_assertions))]
    pub repeat_conversion: bool,
}
pub(crate) struct Many {
    pub allocator: Runs,
}
impl Slots {
    pub fn high(&self) -> u32 {
        self.many
            .as_ref()
            .map_or(self.one.high, |m| m.allocator.high)
    }
    pub fn single(&mut self) -> u32 {
        match k::rc_slots_route(self.many.is_some(), false, self.one.used).unwrap() {
            0 => self.one.take(1),
            1 => self.many.as_mut().unwrap().allocator.take(1),
            _ => unreachable!(),
        }
    }
    pub fn run(&mut self, len: u32) -> u32 {
        let step = k::rc_slots_route(self.many.is_some(), true, self.one.used).unwrap();
        if step as u32 == 2 {
            let mut allocator = std::mem::take(&mut self.one);
            #[cfg(debug_assertions)]
            {
                allocator.searches = 0;
            }
            let used = allocator.used;
            #[cfg(debug_assertions)]
            {
                self.converted += step >> 32;
                #[cfg(test)]
                if self.repeat_conversion {
                    for _ in 0..used {
                        for word in &allocator.free[..used as usize] {
                            std::hint::black_box(word);
                            self.converted += 1;
                        }
                    }
                }
            }
            allocator.used = k::rc_runs_activate(&mut allocator.free, used).unwrap();
            assert_ne!(allocator.used, u32::MAX);
            self.many = Some(Box::new(Many { allocator }));
        }
        self.many.as_mut().unwrap().allocator.take(len)
    }
    pub fn give(&mut self, index: u32, len: u32) {
        let many = self.many.is_some();
        let allocator = self
            .many
            .as_mut()
            .map_or(&mut self.one, |m| &mut m.allocator);
        #[cfg(debug_assertions)]
        {
            allocator.scan = self.scan;
        }
        let steps = allocator.release(index, len, many);
        #[cfg(debug_assertions)]
        {
            self.steps += u64::from(steps);
        }
        #[cfg(not(debug_assertions))]
        let _ = steps;
    }
}

#[derive(Default)]
pub(crate) struct Runs {
    free: Vec<u64>,
    used: u32,
    pub high: u32,
    #[cfg(debug_assertions)]
    pub searches: u64,
    #[cfg(all(test, debug_assertions))]
    pub split: bool,
    #[cfg(all(test, debug_assertions))]
    pub rescan: bool,
    scan: bool,
}
impl Runs {
    pub fn above(high: u32) -> Self {
        Self {
            high,
            ..Self::default()
        }
    }
    pub fn take(&mut self, n: u32) -> u32 {
        #[cfg(all(test, debug_assertions))]
        let (split, rescan) = (self.split, self.rescan);
        #[cfg(not(all(test, debug_assertions)))]
        let (split, rescan) = (false, false);
        let mut s = [self.high, self.used, 0, 0];
        assert!(k::rc_runs_take(&mut s, &mut self.free, n, split, rescan).unwrap());
        self.high = s[0];
        self.used = s[1];
        #[cfg(debug_assertions)]
        {
            self.searches += u64::from(s[3]);
        }
        s[2]
    }
    pub fn give(&mut self, index: u32, len: u32) {
        self.release(index, len, true);
    }
    fn release(&mut self, index: u32, len: u32, many: bool) -> u32 {
        let mut s = [self.high, self.used, 0, 0];
        if self.free.len() == self.used as usize {
            self.free.push(0);
        }
        match k::rc_slots_release(&mut s, &mut self.free, index, len, many, self.scan).unwrap() {
            1 => {}
            2 => return 0,
            _ => panic!("invalid free prefix"),
        }
        self.high = s[0];
        self.used = s[1];
        s[3]
    }
}
