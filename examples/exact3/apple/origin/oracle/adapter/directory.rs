impl Directory {
    fn acquire(
        &self,
        path: &Path,
        epoch: Option<Epoch>,
        admit: Option<&mut Admission<'_>>,
    ) -> Result<Option<(<Self as StoreDirectory>::Handle, Epoch)>, Refusal> {
        let request = crate::k::ao_directory(0, epoch.is_some(), admit.is_some()).unwrap();
        let response = match request {
            1 => self.0.open_next(path).map(Some),
            2 => self.0.open_next_when(path, admit.unwrap()),
            3 => self
                .0
                .open(path, epoch.unwrap())
                .map(|handle| Some((handle, epoch.unwrap()))),
            _ => unreachable!(),
        };
        let completion = match response {
            Ok(Some(_)) => 0,
            Ok(None) => 1,
            Err(_) => 2,
        };
        match crate::k::ao_directory_result(request, completion).unwrap() {
            1 | 3 => Ok(Some(response.unwrap().unwrap())),
            2 => Ok(None),
            5 => Err(response.err().unwrap()),
            _ => unreachable!(),
        }
    }

    fn release(
        &self,
        handle: Option<<Self as StoreDirectory>::Handle>,
        path: Option<&Path>,
    ) -> Result<(), Refusal> {
        let request =
            crate::k::ao_directory(if handle.is_some() { 1 } else { 2 }, false, false).unwrap();
        let response = match request {
            4 => self.0.close(handle.unwrap()),
            5 => self.0.destroy(path.unwrap()),
            _ => unreachable!(),
        };
        match crate::k::ao_directory_result(request, if response.is_ok() { 0 } else { 2 }).unwrap()
        {
            4 => Ok(()),
            5 => Err(response.err().unwrap()),
            _ => unreachable!(),
        }
    }
}
