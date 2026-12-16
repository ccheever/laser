            let reply = String::from_utf8(reply).unwrap();
            // Generated session values never enter an artifact. Normalize
            // the ephemeral port, test directory and random token first.
            let scrub = |text: &str| {
                text.replace(&self.dir.display().to_string(), "/fixture")
                    .replace(&format!(":{}", self.addr.port()), ":4740")
                    .replace(self.token(), &"a".repeat(64))
            };
            let event = (
                shutdown_write,
                scrub(std::str::from_utf8(raw).unwrap()),
                scrub(&reply),
            );
            let mut file=std::fs::OpenOptions::new()
                .create(true).append(true)
                .open(std::env::var_os("SS_FIXTURES").unwrap()).unwrap();
            writeln!(file, "{}",serde_json::to_string(&event).unwrap()).unwrap();
            reply
