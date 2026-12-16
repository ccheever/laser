impl Backup {
    fn xtc_install_receipts(
        &self,
        signer: &Signer,
        receipt: [u8; RECEIPT_BYTES],
        trust_receipt: Option<[u8; TRUST_RECEIPT_BYTES]>,
        failed: impl Fn() -> exact_toolchain::Refusal,
    ) -> Result<()> {
        let directory = self.receipt.parent().expect("the ledger has a directory");
        let mut state = [0; 4];
        let mut stage = None;
        let mut ok = true;
        loop {
            let op = crate::xtc::xtc_receipt_install(trust_receipt.is_some(), ok, &mut state).unwrap();
            ok = match op {
                257 | 515 => {
                    let data = match op {
                        257 => receipt.as_slice(),
                        _ => trust_receipt.as_ref().unwrap().as_slice(),
                    };
                    stage = staged_file(directory, data, fs::Permissions::from_mode(state[3])).ok();
                    stage.is_some()
                }
                258 => stage.take().unwrap().persist(&self.receipt).is_ok(),
                516 => stage.take().unwrap().persist(&self.trust_receipt).is_ok(),
                5 => signer.directory.sync_all().is_ok(),
                6 => { observe("backup", "completed", 1); true }
                7 => return Ok(()),
                8 => return Err(failed()),
                _ => unreachable!("invalid receipt operation {op}"),
            };
        }
    }
}
