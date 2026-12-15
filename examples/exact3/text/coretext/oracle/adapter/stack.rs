            let cached = k::ct_resolved(&self.custom_resolved, plan).unwrap();
            if let Ok(index) = u32::try_from(cached) {
                return FontId(index).at_size(size);
            }
            let kinds=self.custom_stacks.read(&(u32::from(stack),0),None).unwrap_or_default();
            let mut call = 0;
            let mut answer = None;
            loop {
                call = k::ct_stack(plan, &kinds, call, answer.map_or(u64::MAX, u64::from)).unwrap();
                let value = call as u32;
                answer = match call >> 32 {
                    0 => {
                        self.custom_resolved.push((u64::from(plan) << 32) | call);
                        return FontId(value).at_size(size);
                    }
                    1 | 2 => {
                        let name=self.custom_stacks.string((stack.into(),value+1));
                        let name=name.as_str();
                        if call >> 32 == 1 {
                            self.resolve_bundled_family(name, weight, italic)
                        } else {
                            self.named_or_family(name, bold, italic)
                        }.map(|id| id.0)
                    }
                    3 => Some(self.resolve_font(FontId(value), size, weight).0),
                    _ => unreachable!(),
                };
            }
        }
