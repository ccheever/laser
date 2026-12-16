impl Parts {
    fn publish(&mut self, writes: u32, style: u16, site: u32, text: &str) {
        (
            self.static_css,
            self.live_css,
            self.link_ink,
            self.paint_parts,
        ) = crate::web_k::publish_style(
            writes,
            style,
            site,
            text,
            &self.static_css,
            &self.live_css,
            self.link_ink.as_deref(),
            &self.paint_parts,
        );
    }

    fn token(&mut self, name: &str, value: &str) {
        let prior = self
            .tokens
            .iter()
            .map(|(key, text)| (key.to_string(), text.as_bytes().to_owned()))
            .collect();
        self.tokens = crate::web_k::style_tokens(&prior, name, value)
            .into_iter()
            .map(|(k, v)| {
                (
                    StyleId::from_name(&k).unwrap().name(),
                    String::from_utf8(v).unwrap(),
                )
            })
            .collect();
    }
}
