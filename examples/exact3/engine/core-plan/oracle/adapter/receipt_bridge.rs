    pub fn taken(
        &mut self,
        core: &mut CoreSession,
        revision: Option<u64>,
    ) -> Result<(), CoreFault> {
        let mut freeze = [0; 2];
        let made = revision.is_some();
        let result = match core_k::cp_session_take_request(&self.k, made, &mut freeze).unwrap() {
            0 => Ok(0),
            1 => core.freeze_reader((freeze[0] != 0).then_some(freeze[1])),
            code => unreachable!("K freeze request {code}"),
        };
        let status = core_k::cp_session_taken(
            &mut self.k, made, result.is_ok(), revision.unwrap_or(0),
            result.as_ref().copied().unwrap_or(0),
        ).unwrap();
        match status {
            0 => Ok(()),
            34 => Err(result.unwrap_err()),
            code => unreachable!("K freeze reply {code}"),
        }
    }

    pub fn settle(
        &mut self,
        core: &mut CoreSession,
        revision: u64,
        present: bool,
    ) -> Result<(), CoreFault> {
        let mut epoch = [0];
        let request = core_k::cp_session_settle_receipt(&self.k, revision, present, &mut epoch).unwrap();
        let result = match request {
            0 => return Ok(()),
            1 => core.acknowledge(epoch[0]).map(|()| 0),
            2 => core.republish_whole(epoch[0]),
            34 => return Err(CoreFault::StaleBase),
            code => unreachable!("K host receipt {code}"),
        };
        let status = core_k::cp_session_receipt_reply(
            &mut self.k, revision, request, u32::from(result.is_err()),
            result.as_ref().copied().unwrap_or(0),
        ).unwrap();
        match status {
            0 => Ok(()),
            1 => Err(result.unwrap_err()),
            code => unreachable!("K host reply {code}"),
        }
    }
}
