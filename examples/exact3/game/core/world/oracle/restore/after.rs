        if let Some((mut file, before)) = observed {
            use std::io::Write;
            // Intern only for this call. The capture and replaced list keep
            // the old addresses live through these observations.
            let mut ids = vec![0];
            let mut token = |id| -> usize {
                if let Some(i) = ids.iter().position(|v| *v == id) { return i; }
                ids.push(id);
                ids.len()-1
            };
            let skip = self.fault(ContentFault::SkipRestore);
            writeln!(file, "restore {} {} {}", before.len(), revision.0, skip as u8).unwrap();
            for (i, (old, mark, hash)) in before.into_iter().enumerate() {
                let s = &self.slots[i];
                let saved = capture.content_hashes[i];
                let after = s.hash.get();
                writeln!(file, "slot {} {} {} {} {} {} {} {} {} {} {} {}",
                    token(old), mark, s.content as u8, hash.is_some() as u8, hash.unwrap_or_default(),
                    token(resource_id(&capture.values[i])), saved.is_some() as u8, saved.unwrap_or_default(),
                    token(resource_id(&s.value.borrow())), s.mark.get(), after.is_some() as u8,
                    after.unwrap_or_default()).unwrap();
            }
            write!(file, "replaced {}", replaced.len()).unwrap();
            for value in &replaced {
                write!(file, " {}", token(resource_id(value))).unwrap();
            }
            writeln!(file).unwrap();
        }
