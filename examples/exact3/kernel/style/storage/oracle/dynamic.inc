        let value = metric.as_ref().map_or(Some(value), Option::as_ref);
        let mut next = StyleMask::EMPTY;
        let action = laser_style::ks_style_props_set_dynamic(
            id.bit(), value.is_some(), &self.mask.words, &mut next.words,
        ).unwrap();
        if action == 1 { return Ok(()); }
        let value = value.unwrap();
        let (relative, converted) = crate::style::relative::prepare(id, value)?;
        let value = converted.as_ref().unwrap_or(value);
        match action {
            /* actions */
            _ => unreachable!(),
        }
        self.relative.put(id, relative);
        self.mask = next;
