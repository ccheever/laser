// Read the projection back into the return types required by Rust callers.
// The required field is a loan of arbitrary JSON. Preserve it by key.
impl crate::targets_binding::Fields<'_> {
    fn target_interface(&mut self, declaration: &Value) -> InterfaceRequirements {
        let mut operations: Vec<_> = (0..self.word()).map(|_| self.target_operation()).collect();
        let config = self.target_config(declaration);
        while !self.0.is_empty() {
            let name = self.read();
            let alternatives = self.target_strings();
            operations.push(Operation {name, alternatives, grants: vec![]});
        }
        InterfaceRequirements { operations, config }
    }

    fn target_grants(&mut self) -> Vec<GrantSpec> {
        (0..self.word()).map(|_| match self.word() {
            9 => GrantSpec::Capability { name: self.read() },
            10 => GrantSpec::UrlOrigin { capability: self.read(), arg: self.read() },
            11 => GrantSpec::PathPrefix { capability: self.read(), arg: self.read() },
            _ => unreachable!(),
        }).collect()
    }

    fn target_operation(&mut self) -> Operation {
        Operation { name: self.read(), grants: self.target_grants(), alternatives: vec![] }
    }

    fn target_config(&mut self, value: &Value) -> LegacyConfig {
        (0..self.word()).map(|_| {
            let platform = self.read();
            let fields = (0..self.word()).map(|_| {
                let key = self.read();
                let kind = self.read();
                let missing = (self.word()!=0).then(|| self.read());
                let required = value["config"][&platform][&key]["required"].clone();
                (key, LegacySetting { required, missing, kind })
            }).collect();
            (platform, fields)
        }).collect()
    }

    fn target_strings(&mut self) -> Vec<String> {
        (0..self.word()).map(|_| self.read()).collect()
    }

    fn target_refusals(&mut self) -> BTreeMap<String,String> {
        (0..self.word()).map(|_| (self.read(),self.read())).collect()
    }

    fn target_requirements(&mut self) -> BTreeMap<String,Requirements> {
        (0..self.word()).map(|_| (self.read(),Requirements {
            grants: self.target_grants(),
            required_config_keys: self.target_strings(),
            usage_descriptions: self.target_strings(),
            android_permissions: self.target_strings(),
            target_refusals: self.target_refusals(),
        })).collect()
    }
}
