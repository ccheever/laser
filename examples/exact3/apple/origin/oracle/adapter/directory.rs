impl Directory {
    fn acquire(
        &self,
        path: &Path,
        epoch: Option<Epoch>,
        admit: Option<&mut Admission<'_>>,
    ) -> Result<Option<(<Self as StoreDirectory>::Handle, Epoch)>, Refusal> {
        match crate::k::ao_directory(0, epoch.is_some(), admit.is_some()).unwrap() {
            1 => self.0.open_next(path).map(Some),
            2 => self.0.open_next_when(path, admit.unwrap()),
            3 => self
                .0
                .open(path, epoch.unwrap())
                .map(|handle| Some((handle, epoch.unwrap()))),
            _ => unreachable!(),
        }
    }

    fn release(
        &self,
        handle: Option<<Self as StoreDirectory>::Handle>,
        path: Option<&Path>,
    ) -> Result<(), Refusal> {
        match crate::k::ao_directory(if handle.is_some() { 1 } else { 2 }, false, false).unwrap() {
            4 => self.0.close(handle.unwrap()),
            5 => self.0.destroy(path.unwrap()),
            _ => unreachable!(),
        }
    }
}
