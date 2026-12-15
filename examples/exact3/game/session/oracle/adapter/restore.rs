impl<V: crate::ViewStorage> Session<V> {
    pub fn restore_settings(&mut self, settings: PlayerSettings) -> Result<(), Refusal> {
        self.apply_settings(settings, false)
    }
    pub fn restore_volumes(&mut self, settings: PlayerSettings) {
        self.apply_settings(settings, true)
            .expect("volume-only transfer cannot rebind");
    }
    fn apply_settings(
        &mut self,
        settings: PlayerSettings,
        only_levels: bool,
    ) -> Result<(), Refusal> {
        let PlayerSettings {
            mut bindings,
            volumes,
        } = settings;
        let present = bindings.is_some();
        let installed = self.device_bindings().is_some();
        let mut action = crate::ffi::gs_restore(0, present, installed, only_levels, false).unwrap();
        let mut failure = None;
        loop {
            let effect = match action {
                1 => self.devices(bindings.take().unwrap()),
                2 => self.rebind(bindings.take().unwrap()),
                3 => {
                    self.volumes = volumes;
                    return Ok(());
                }
                4 => return Err(failure.unwrap()),
                _ => unreachable!(),
            };
            failure = effect.err();
            action =
                crate::ffi::gs_restore(action, present, installed, only_levels, failure.is_some())
                    .unwrap();
        }
    }
    pub fn volumes(&self) -> &[Volume] {
        &self.volumes
    }
    pub fn settings(&self) -> PlayerSettings {
        let source: Vec<u64> = self
            .volumes
            .iter()
            .flat_map(|v| [v.bus, v.level as u64])
            .collect();
        let mut dst = vec![0; source.len()];
        let n = crate::ffi::gs_volume_snapshot(&source, &mut dst).unwrap();
        assert_eq!(n as usize, self.volumes.len());
        PlayerSettings {
            bindings: self.settings_bindings(),
            volumes: PlayerSettings::materialize(&dst, n),
        }
    }
}
