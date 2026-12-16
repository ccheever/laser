
// Test-only access to the original private storage. All replacements go
// through the unmodified Book and terminal_reload methods.
#[cfg(test)]
impl terminal_surface::Samples {
    fn new(sample: terminal_surface::Sample, project: terminal_surface::Project) -> Self {
        Self { sample, rows: vec![], project }
    }
    fn link(&mut self, row: usize) { self.rows.push(row); }
    fn sample(&self) -> terminal_surface::Sample { self.sample.clone() }
    fn contains(&self, row: usize) -> bool { self.rows.binary_search(&row).is_ok() }
}
