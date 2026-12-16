//! Tie the host's revision numbers to the immutable epochs it presents.
//! Adapter: the state and every decision are K's (scene/host.lsrk); the session
//! calls a decision names are made here.
use super::{CoreFault, CoreSession};

#[derive(Default)]
pub struct HostPublication {
    /// K's state: dirty, route, whole projection forced, revision in flight (flag,
    /// revision, epoch), recovery (flag, epoch), the acknowledged revision.
    k: [u64; 9],
}
impl HostPublication {
    pub fn changed(&mut self, route: bool) {
        core_k::core_host_changed(&mut self.k, route).unwrap();
    }
    #[cfg(exact_tier2_text)]
    pub fn force_whole_projection(&mut self) {
        core_k::core_host_force_whole(&mut self.k).unwrap();
    }
    pub fn dirty(&self) -> bool {
        core_k::core_host_word(&self.k, 0).unwrap() != 0
    }
    /// A route change waits for this publication.
    pub fn routed(&self) -> bool {
        core_k::core_host_word(&self.k, 1).unwrap() != 0
    }
    pub fn recovering(&self) -> bool {
        core_k::core_host_recovering(&self.k).unwrap()
    }
    /// The last publication the host confirmed, even while the next is in flight.
    pub fn acknowledged_revision(&self) -> u64 {
        core_k::core_host_word(&self.k, 8).unwrap()
    }
    pub fn in_flight(&self) -> bool {
        core_k::core_host_word(&self.k, 3).unwrap() != 0
    }
    pub fn ready(&mut self, core: &CoreSession) -> bool {
        core_k::core_host_ready(&mut self.k, core.has_revision()).unwrap()
    }
    pub fn taken(
        &mut self,
        core: &mut CoreSession,
        revision: Option<u64>,
    ) -> Result<(), CoreFault> {
        let mut epoch = 0;
        if revision.is_some() {
            let recovery = (core_k::core_host_word(&self.k, 6).unwrap() != 0)
                .then(|| core_k::core_host_word(&self.k, 7).unwrap());
            epoch = core.freeze_reader(recovery)?;
        }
        core_k::core_host_taken(&mut self.k, revision.is_some(), revision.unwrap_or(0), epoch).unwrap();
        Ok(())
    }
    pub fn settle(
        &mut self,
        core: &mut CoreSession,
        revision: u64,
        present: bool,
    ) -> Result<(), CoreFault> {
        let mut epoch = [0u64; 1];
        let mut recovery = 0;
        match core_k::core_host_settle(&self.k, revision, present, &mut epoch).unwrap() {
            0 => return Ok(()),
            1 => core.acknowledge(epoch[0])?,
            2 => recovery = core.republish_whole(epoch[0])?,
            34 => return Err(CoreFault::StaleBase),
            code => unreachable!("K host settle {code}"),
        }
        core_k::core_host_settled(&mut self.k, revision, present, recovery).unwrap();
        Ok(())
    }
}
