// Compare the K iterator with recursive descent, independent of JSON rendering.
#[allow(dead_code)]
mod k {
    include!(env!("ST_ABI"));
}

struct Check {
    seed: u64,
    cursor: k::StTraversal,
    levels: [k::StControlLevel; 34],
    members: u64,
    deepest: usize,
    source: bool,
}

impl Check {
    fn random(&mut self) -> u32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        self.seed as u32
    }

    fn next(&mut self, count: u32, raw: bool) -> u32 {
        k::st_field_next(&mut self.cursor, &mut self.levels, count, raw, self.source).unwrap()
    }

    fn record(&mut self, depth: usize, visible: bool, chain: bool) {
        self.deepest = self.deepest.max(depth);
        let count = if depth == 33 {
            0
        } else if chain {
            1
        } else {
            [0, 0, 0, 1, 1, 2, 2, 3][self.random() as usize % 8]
        };
        for index in 0..count {
            assert_eq!(self.next(count, false), 1);
            let expected = k::StControlLevel { index, count, source: u32::from(visible) };
            assert_eq!(self.cursor.depth as usize, depth);
            assert_eq!(self.levels[depth], expected);
            let written = self.random() & 1 != 0;
            assert_eq!(self.next(count, written), 2);
            assert_eq!(self.cursor.depth as usize, depth + 1);
            self.record(depth + 1, visible && written, chain);
            assert_eq!(self.cursor.depth as usize, depth);
            assert_eq!(self.levels[depth], expected);
            self.members += 1;
        }
        assert_eq!(self.next(count, false), if depth == 0 { 0 } else { 3 });
    }
}

fn main() {
    let mut check = Check {
        seed: 0x55d5a4be,
        cursor: Default::default(),
        levels: [Default::default(); 34],
        members: 0,
        deepest: 0,
        source: false,
    };
    for i in 0..1_000_000 {
        check.cursor = Default::default();
        check.source = i % 2 == 0;
        check.record(0, check.source, i % 997 == 0);
    }
    assert_eq!(check.deepest, 33);
    println!("1000000 trees, {} members, depth {}", check.members, check.deepest);
}
