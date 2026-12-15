    pub fn open_kept_for_account(
        &mut self,
        url: &str,
        account_key: &str,
        kept: &[u8],
    ) -> Result<String, Refusal> {
        self.ce_boot(url, Some(account_key), kept)
    }

    fn ce_boot(
        &mut self,
        url: &str,
        account: Option<&str>,
        kept: &[u8],
    ) -> Result<String, Refusal> {
        use exact_core_plan::kept::KeptImage;
        let mut action = 0;
        let mut success = false;
        let mut decoded = None;
        let mut result = None;
        let opened = self.session.is_some();
        let declared = self.ce_has_kept(opened, account, !kept.is_empty());
        loop {
            action = ce_bindings::ce_open_kept(
                action, opened, DATA, declared, account.is_some(),
                account.is_some_and(|key| !key.is_empty()), !kept.is_empty(), success,
            ).unwrap();
            match action {
                1 => return Err(Refusal {
                    reason: Reason::Table,
                    detail: "session is already open".into(),
                    fix: "call open",
                }),
                3 => {
                    decoded = match account {
                        Some(key) => KeptImage::decode_for_account(&self.plan, kept, Some(key)),
                        None => KeptImage::decode(&self.plan, kept),
                    };
                    success = decoded.is_some();
                }
                2 | 4 | 5 => {
                    let seed = if action == 4 { Some(decoded.as_ref().unwrap()) } else { None };
                    let opened = self.open_with_seed(url, seed);
                    success = opened.is_ok();
                    result = Some(opened);
                }
                6 | 7 => {
                    let image = if action == 6 {
                        decoded.unwrap()
                    } else {
                        KeptImage::for_account(account.unwrap().to_owned())
                    };
                    self.kept = Some(Box::new(KeptStore {
                        image,
                        dirty: false,
                        conditional: alloc::collections::BTreeMap::new(),
                    }));
                    return result.unwrap();
                }
                8 | 9 => return result.unwrap(),
                other => panic!("bad boot request {other}"),
            }
        }
    }
