impl SwiftHooks {
    fn swift_bits(&self) -> [u8;121] {
        [/* fields */]
    }

    fn provider_loans(&self, shared: bool) -> [String;4] {
        let [mut session, mut viewport, mut owner, mut app] = [String::new(),String::new(),String::new(),String::new()];
        window_hooks::emit_session_hooks(&mut session, self.window_host, self.in_app_abi,
            self.in_app_styled, self.resident, self.route_split, &self.route_splits, &self.route_detents);
        self.emit_viewport_hooks(&mut viewport);
        window_hooks::emit_owner_hooks(&mut owner, self);
        window_hooks::emit_app_hooks(&mut app, shared, self.ibex_carrier);
        [session,viewport,owner,app]
    }

    fn contacts(&self) -> Vec<u8> {
        let mut bytes=Vec::new();
        for name in &self.contact_surfaces {
            bytes.extend(u32::try_from(name.len()).unwrap().to_le_bytes());
            bytes.extend(name.as_bytes());
        }
        bytes
    }
}
