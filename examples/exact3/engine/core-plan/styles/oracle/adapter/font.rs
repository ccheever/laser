        let mut pool = Vec::new();
        let mut put = |text: &str| {
            let lo = u32::try_from(pool.len()).unwrap();
            pool.extend_from_slice(text.as_bytes());
            (u64::from(u32::try_from(pool.len()).unwrap()) << 32) | u64::from(lo)
        };
        let mut words = Vec::new();
        for (name, args) in commands.iter() {
            let (kind, number, text) = match args.as_slice() {
                [v] if v.as_number().is_some() => (1, v.as_number().unwrap().to_bits(), ""),
                [v] if v.as_str().is_some() => (0, 0, v.as_str().unwrap()),
                _ => (2, 0, ""),
            };
            words.extend([put(name), args.len() as u64, kind, number, put(text)]);
        }
        let mut decisions = vec![0; commands.len()];
        let mut pending = [0; 3];
        let status = crate::styles::ffi::cp_styles_commands(
            &pool, &words, self.host.points().to_bits(), self.forward, &mut decisions, &mut pending
        ).unwrap();
        assert!(status < 2);
        let mut answers = decisions.into_iter();
        commands.retain(|(name, args)| {
            let answer = answers.next().unwrap();
            if answer == 0 {
                let mut shown = String::new();
                if let [value] = args.as_slice() {
                    crate::untyped(value, &mut shown);
                }
                journal.push(format!(
                    "{name}({shown}) refused. Use a positive size or percentage, or medium."
                ));
            }
            answer == 2
        });
        if status == 0 { return Ok(None); }
        let body = BodyFont::from_points(f32::from_bits(pending[2] as u32)).unwrap();
        turn.set_body_font(&self.roots, body)?;
        Ok(Some(match pending[0] {
            0 => Size::Host,
            1 => Size::Fixed(body),
            2 => Size::Share(f64::from_bits(pending[1])),
            _ => unreachable!(),
        }))
