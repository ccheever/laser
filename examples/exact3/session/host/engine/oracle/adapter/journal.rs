// K assigns all byte spans and slots, including the typed reply pool.
struct Journal {
    rows: Vec<u64>,
    data: Vec<u8>,
    replies: Replies,
}
impl Default for Journal {
    fn default() -> Self {
        Self {
            rows: vec![0; 3],
            data: vec![],
            replies: Replies::default(),
        }
    }
}
impl Journal {
    fn len(&self) -> usize {
        self.rows[0] as usize
    }
    #[cfg(test)]
    fn push(&mut self, entry: Entry) {
        self.try_push(entry).unwrap()
    }
    fn try_push(&mut self, entry: Entry) -> Done<()> {
        use Record::*;
        use exact_session_host::{ScrollMotion, StyleChange};
        let (r, v) = entry;
        let (x, a, b, c): (u64, &str, &str, &str) = match &r {
            Open(s) | Press(s) => (0, s, "", ""),
            Type { test_id, text } => (0, test_id, text, ""),
            Scroll { test_id, motion } => match motion {
                ScrollMotion::Start => (0, test_id, "S", ""),
                ScrollMotion::End => (0, test_id, "E", ""),
                ScrollMotion::By(v) => (v.to_bits(), test_id, "B", ""),
                ScrollMotion::Offset(v) => (v.to_bits(), test_id, "O", ""),
            },
            Clock { by_ms } => (
                by_ms.map_or(0, f64::to_bits),
                if by_ms.is_some() { "+" } else { "" },
                "",
                "",
            ),
            SetStyle {
                test_id,
                property,
                value,
            } => match value {
                StyleChange::Set(s) => (1, test_id, property, s),
                StyleChange::Remove => (0, test_id, property, ""),
            },
            SetToken { name, value, .. } => (0, name, value, ""),
            _ => (0, "", "", ""),
        };
        let need = k::se_needs(
            &self.rows,
            a.len().try_into().map_err(|_| other())?,
            b.len().try_into().map_err(|_| other())?,
            c.len().try_into().map_err(|_| other())?,
        )
        .unwrap();
        if need == u64::MAX {
            return Err(other());
        }
        let capacity = k::se_capacity(
            self.data.len().try_into().map_err(|_| other())?,
            need & 0xffff_ffff,
        )
        .unwrap();
        let cells = (need >> 32) as usize;
        if capacity == u32::MAX {
            return Err(other());
        }
        self.rows
            .try_reserve(cells - self.rows.len())
            .map_err(|_| other())?;
        self.data
            .try_reserve(capacity as usize - self.data.len())
            .map_err(|_| other())?;
        if let Reply { capability, reply } = &r {
            self.replies.stage(self.rows[2] as u32, capability, reply)?;
        }
        self.rows.resize(cells, 0);
        self.data.resize(capacity as usize, 0);
        let slot = k::se_append(
            &mut self.rows,
            &mut self.data,
            tag(&r),
            v.map_or(99, |x| x as u32),
            x,
            a.as_bytes(),
            b.as_bytes(),
            c.as_bytes(),
        )
        .unwrap();
        if slot == u32::MAX {
            return Err(other());
        }
        if slot != 0 {
            assert_eq!(u64::from(slot), self.rows[2]);
        }
        Ok(())
    }
    fn clear(&mut self) {
        let held = self.rows[2];
        assert_eq!(u64::from(k::se_clear(&mut self.rows).unwrap()), held);
        self.replies = Replies::default();
    }
    fn get(&self, i: usize) -> Option<Entry> {
        use Record::*;
        use exact_session_host::{ScrollMotion, StyleChange};
        let mut row = [0; 6];
        if !k::se_row(&self.rows, i.try_into().ok()?, &mut row).unwrap() {
            return None;
        }
        let [tag, verdict, x, a, b, c] = row;
        let text = |span: u64| {
            let at = (span >> 32) as usize;
            String::from_utf8(self.data[at..at + (span as u32 as usize)].to_vec()).unwrap()
        };
        let r = match tag {
            3 => Open(text(a)),
            4 => Press(text(a)),
            5 => Type {
                test_id: text(a),
                text: text(b),
            },
            6 => Back,
            7 => Scroll {
                test_id: text(a),
                motion: match text(b).as_str() {
                    "S" => ScrollMotion::Start,
                    "E" => ScrollMotion::End,
                    "B" => ScrollMotion::By(f64::from_bits(x)),
                    "O" => ScrollMotion::Offset(f64::from_bits(x)),
                    _ => unreachable!(),
                },
            },
            13 => self.replies.get(x as usize),
            8 => Clock {
                by_ms: (a as u32 != 0).then(|| f64::from_bits(x)),
            },
            20 => SetToken {
                name: text(a),
                value: text(b),
                range: None,
            },
            21 => SetStyle {
                test_id: text(a),
                property: text(b),
                value: if x == 0 {
                    StyleChange::Remove
                } else {
                    StyleChange::Set(text(c))
                },
            },
            _ => unreachable!(),
        };
        Some((r, Verdict::ALL.get(verdict as usize).copied()))
    }
    #[cfg(test)]
    fn last(&self) -> Option<Entry> {
        self.get(self.len().checked_sub(1)?)
    }
}
impl std::fmt::Debug for Journal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list()
            .entries((0..self.len()).map(|i| self.get(i).unwrap()))
            .finish()
    }
}
