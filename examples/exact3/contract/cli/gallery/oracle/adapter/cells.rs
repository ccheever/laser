#[path="abi/cells.rs"]
mod cell_abi;

type Variants = [(String, Vec<String>)];
type Rows = Vec<Vec<(String, String)>>;

#[derive(Default)]
struct Text<'a> {
    strings: Vec<&'a str>,
}

impl<'a> Text<'a> {
    fn id(&mut self, s: &'a str) -> u32 {
        if let Some(i) = self.strings.iter().position(|&t| t == s) {
            return i.try_into().unwrap();
        }
        self.strings.push(s);
        (self.strings.len()-1).try_into().unwrap()
    }

    fn pack(&mut self, variants: &'a Variants) -> Vec<u32> {
        let mut words = Vec::new();
        for (p, options) in variants {
            words.push(self.id(p));
            words.push(options.len().try_into().unwrap());
            words.extend(options.iter().map(|s| self.id(s)));
        }
        words
    }
}

/// Emit the default values followed by each single-property variation.
pub fn cells(variants: &Variants) -> Rows {
    let mut text = Text::default();
    let data = text.pack(variants);
    let mut dst = vec![0; data.len().max(1)];
    loop {
        let n = cell_abi::cli_cells(&data, &mut dst).unwrap();
        if n == -1 && dst.len() < u32::MAX as usize {
            dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize), 0);
            continue;
        }
        assert!(n >= 1);
        if dst[0] == 0 {
            return vec![vec![]];
        }
        let string = |i: u32| text.strings[i as usize].to_owned();
        return dst[1..n as usize].chunks_exact(2 * dst[0] as usize)
            .map(|row| row.chunks_exact(2).map(|p| (string(p[0]), string(p[1]))).collect())
            .collect();
    }
}
