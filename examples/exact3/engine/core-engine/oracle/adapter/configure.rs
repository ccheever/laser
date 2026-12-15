    fn ce_configure(&mut self, op: u32, enabled: bool) -> u32 {
        #[cfg(exact_canvas_images)]
        let portable = self.view.sites.portable_symbols;
        #[cfg(not(exact_canvas_images))]
        let portable = false;
        let mut prefs = [
            self.host.native_button_sizing as u8,
            self.window.rooted as u8,
            self.view.sites.back_guards as u8,
            portable as u8,
        ];
        let action = ce_bindings::ce_configure(
            &mut prefs, op, enabled, self.session.is_some(), cfg!(exact_canvas_images),
        ).unwrap();
        assert_ne!(action, u32::MAX);
        self.host.native_button_sizing = prefs[0] != 0;
        self.window.rooted = prefs[1] != 0;
        self.view.sites.back_guards = prefs[2] != 0;
        #[cfg(exact_canvas_images)]
        {
            self.view.sites.portable_symbols = prefs[3] != 0;
        }
        action
    }

    pub fn set_native_button_sizing(&mut self, enabled: bool) {
        match self.ce_configure(0, enabled) {
            0 => (),
            1 => self.session.as_mut().unwrap().set_native_button_sizing(self.host.native_button_sizing),
            other => panic!("unexpected sizing request {other}"),
        }
    }

    pub fn set_rooted(&mut self, rooted: bool) {
        assert_eq!(self.ce_configure(1, rooted), 0);
    }

    pub fn open_rooted(&mut self, url: &str) -> Result<String, Refusal> {
        assert_eq!(self.ce_configure(2, false), 2);
        self.open(url)
    }

    pub fn select_back_guards(&mut self) -> Result<(), String> {
        assert_eq!(self.ce_configure(3, false), 0);
        Ok(())
    }

    pub fn set_portable_symbols(&mut self, enabled: bool) {
        assert_eq!(self.ce_configure(4, enabled), 0);
    }
