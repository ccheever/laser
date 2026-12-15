impl Settings {
    pub(crate) fn history_rows(&self, input:&mut crate::history_input::Input) {
        for (name,slot) in &self.slots {
            input.text(name);
            input.m.push(slot.from.len() as u32);
            for legacy in &slot.from {
                input.text(&legacy.key);
                input.m.push(legacy.path.len() as u32);
                for component in &legacy.path {input.text(component);}
            }
        }
    }
    pub(crate) fn history_header(&self)->(&str,u32) {(&self.namespace,self.version.get())}
}
