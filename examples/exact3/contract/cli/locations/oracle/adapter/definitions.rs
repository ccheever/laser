// Only the new tails are unpublished. Previous sources retain their offsets.
#[derive(Default)]
struct Definitions {
    tokens: Vec<u32>,
    aliases: Vec<u32>,
    dials: Vec<u32>,
    decls: Vec<u32>,
}
impl Definitions {
    fn append(&mut self, source: u32, base: u32, fields: &[u32]) -> Result<(), i64> {
        let t = self.tokens.len();
        let a = self.aliases.len();
        let d = self.dials.len();
        let b = self.decls.len();
        let count = fields.len() / 8;
        self.tokens.resize(t + 6 * count, 0);
        self.aliases.resize(a + 2 * count, 0);
        self.dials.resize(d + 6 * count, 0);
        self.decls.resize(b + 2 * count, 0);
        let n = cli_k::cli_loc_definitions(
            source,
            base,
            fields,
            &mut self.tokens[t..],
            &mut self.aliases[a..],
            &mut self.dials[d..],
            &mut self.decls[b..],
        )
        .unwrap();
        let (nt, nd) = if n < 0 {
            (0, 0)
        } else {
            (n as u32 as usize, (n >> 32) as usize)
        };
        self.tokens.truncate(t + 6 * nt);
        self.aliases.truncate(a + 2 * nt);
        self.dials.truncate(d + 6 * nd);
        self.decls.truncate(b + 2 * nd);
        if n < 0 { Err(n) } else { Ok(()) }
    }
}
