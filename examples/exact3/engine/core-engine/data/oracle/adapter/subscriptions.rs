use super::*;
use ce_bindings::ce_publish_module_value;
impl<const E: bool, const R: bool, const S: u32> CoreEngine<true, E, R, S> {
    pub fn publish_module_value(
        &mut self,
        cap: &Capability,
        sequence: u64,
        value: exact_plan::Value,
    ) -> Verdict {
        let admission = self
            .check_reply_admitted_data(cap)
            .err()
            .unwrap_or(Verdict::Accepted);
        let target = self
            .session
            .as_ref()
            .and_then(|s| s.work_target(cap.record));
        let index = match target {
            Some(exact_core_plan::WorkTarget::Resource(i)) => Some(i as u64),
            _ => None,
        };
        let mut walk = [0; 2];
        let mut spare = [0; 67];
        let mut completion = 0;
        let mut payload = Some(value);
        loop {
            let pages = self.module_samples.len() as u64;
            let page = walk[0] as usize;
            let code = ce_publish_module_value(
                self.module_samples
                    .get_mut(page)
                    .map_or(&mut [][..], |a| &mut a[..]),
                &mut walk,
                &mut spare,
                pages,
                true,
                admission as u32,
                self.session.is_some(),
                index.is_some(),
                index.unwrap_or_default(),
                cap.record.ticket(),
                sequence,
                completion,
            )
            .unwrap();
            match code {
                35 => continue,
                32 | 33 => {
                    if code == 32 {
                        self.module_samples.reserve(1);
                    }
                    completion = match self
                        .session
                        .as_mut()
                        .unwrap()
                        .publish_module_value(cap.record, payload.take().unwrap())
                    {
                        Ok(_) => 1,
                        Err(_) => 2,
                    }
                }
                34 | 36 => {
                    if code == 36 {
                        self.module_samples.push(spare);
                    }
                    self.view.status.changed(false);
                    return Verdict::Accepted;
                }
                v => return Verdict::ALL[v as usize],
            }
        }
    }
}
impl<const E: bool, const R: bool, const S: u32> CoreEngine<false, E, R, S> {
    pub fn publish_module_value(
        &mut self,
        _: &Capability,
        _: u64,
        _: exact_plan::Value,
    ) -> Verdict {
        Verdict::ALL[ce_publish_module_value(
            &mut [],
            &mut [],
            &mut [],
            0,
            false,
            0,
            false,
            false,
            0,
            0,
            0,
            0,
        )
        .unwrap() as usize]
    }
}
