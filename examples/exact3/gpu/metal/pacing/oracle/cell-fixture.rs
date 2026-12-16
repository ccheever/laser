// Let the fixture seed and inspect the same row as the executor.
impl From<Option<Pending>> for PendingLoan {
    fn from(value: Option<Pending>) -> Self {
        let mut cell=Self::default();
        if let Some(p)=value { cell.replace(p); }
        cell
    }
}
impl PendingLoan {
    fn as_ref(&self) -> Option<&gm_pacing_store::GmPacingCell> {
        self.is_some().then_some(&self.row)
    }
}
