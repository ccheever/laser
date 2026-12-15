#[derive(serde::Serialize, Default)]
struct LoResources {
    ids: Vec<String>,
    rows: Vec<u64>,
    names: Vec<u64>,
    members: Vec<u32>,
    text: String,
}

impl LoResources {
    fn intern(&mut self, name: &str) -> u32 {
        if let Some(i) = self.names.iter().position(|&s| self.unpack(s) == name) {
            return i.try_into().unwrap();
        }
        let index = self.names.len().try_into().unwrap();
        self.names
            .push((self.text.len() as u64) << 32 | name.len() as u64);
        self.text.push_str(name);
        index
    }

    fn unpack(&self, span: u64) -> &str {
        let start = (span >> 32) as usize;
        &self.text[start..start + span as u32 as usize]
    }

    fn list(&mut self, names: &[String]) -> u64 {
        let span = (self.members.len() as u64) << 32 | names.len() as u64;
        for name in names {
            let slot = self.intern(name);
            self.members.push(slot);
        }
        span
    }

    fn pack(units: &[Unit]) -> Self {
        let mut r = Self::default();
        for unit in units {
            let name = unit.publishes.as_deref().map_or(u32::MAX, |s| r.intern(s));
            let exclusive = r.list(&unit.exclusive);
            let prebuilt = r.list(&unit.prebuilt);
            let key =
                unit.publishes.is_some() && crate::hourly::artifacts::check_key(unit).is_some();
            r.ids.push(unit.id.clone());
            r.rows.extend([
                unit.gate.map_or(0, |x| 1 + x as u64),
                unit.simulator_slots.is_some() as u64,
                unit.simulator_slots.unwrap_or_default() as u64,
                unit.prepare.is_some() as u64,
                unit.build_prepare.is_some() as u64,
                unit.tool_build.is_some() as u64,
                key as u64,
                unit.platform.map_or(u32::MAX, |x| x as u32) as u64,
                unit.daily as u64,
                name as u64,
                exclusive,
                prebuilt,
            ]);
        }
        r
    }
}
