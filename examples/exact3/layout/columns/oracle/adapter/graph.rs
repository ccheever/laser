use super::*;
fn rect(d: &[i32]) -> LayoutRect {
    LayoutRect {
        x: U::from_raw(d[0]),
        y: U::from_raw(d[1]),
        width: U::from_raw(d[2]),
        height: U::from_raw(d[3]),
    }
}
fn point(d: &[i32]) -> LayoutPoint {
    LayoutPoint {
        x: U::from_raw(d[0]),
        y: U::from_raw(d[1]),
    }
}
fn bases(d: &[i32]) -> Baselines {
    Baselines {
        first: (d[0] != 0).then(|| U::from_raw(d[1])),
        last: (d[2] != 0).then(|| U::from_raw(d[3])),
    }
}
fn placed(d: &[i32]) -> PlacedChild {
    PlacedChild {
        offset: point(&d[1..]),
        fragment: FragmentId(d[0] as u32),
    }
}
impl Bridge {
    fn install(&mut self, a: &FragmentArena, i: u32, retained: bool) {
        let mut d = [0; 20];
        let kind = self.session.piece(0, i, &mut d).unwrap();
        let mut id = FragmentId(d[0] as u32);
        if cfg!(debug_assertions) && retained {
            protocol(k::lc_host_check(22, 0, a.contains(id)).unwrap());
        }
        if kind != 0 {
            let mut f = (*a.get(id)).clone();
            f.index = d[1] as u32;
            f.size.height = U::from_raw(d[2]);
            f.overflow = rect(&d[3..]);
            f.baselines = bases(&d[7..]);
            if d[19] != 0 {
                let mut children = Vec::new();
                let mut j = d[11] as u32;
                while j != u32::MAX {
                    let mut row = [0; 3];
                    j = self.session.child(0, j, &mut row).unwrap();
                    children.push(placed(&row));
                }
                f.children = children.into();
            }
            if d[18] != 0 {
                if d[17] != 0 {
                    f.border.top = ZERO;
                    f.padding.top = ZERO;
                }
                if d[15] != 0 {
                    f.border.bottom = ZERO;
                    f.padding.bottom = ZERO;
                }
                f.break_token = None;
                f.scroll = None;
                if let Some(lines) = f.lines {
                    let cut = block::lines::cut_lines(
                        &a.lines(lines),
                        U::from_raw(d[12]),
                        U::from_raw(d[13]),
                        U::from_raw(d[14]),
                    );
                    let mut lookup = LineIntern::of(cut);
                    loop {
                        if let Some(id) = a.poll_lines(&mut lookup, &mut Budget::new(u32::MAX)) {
                            f.lines = Some(id);
                            break;
                        }
                    }
                }
            }
            let lines = f.lines;
            id = a.insert(f);
            if d[18] != 0 {
                if let Some(lines) = lines {
                    a.release_lines(lines)
                }
            }
        }
        if d[16] != 0 {
            a.retain(id)
        }
        assert!(self.session.installed(0, i, id.0).unwrap());
    }
    pub(super) fn materialize(&mut self, c: &StepContext<'_>, _b: &mut Budget, d: &[i32]) {
        #[cfg(debug_assertions)]
        {
            let w = &mut _b.layout_work;
            w.column_answers += d[2] as u32;
            w.column_placements += d[3] as u32;
            w.column_retained += d[4] as u32;
            w.column_overflow_tracks += d[5] as u32;
            w.column_static_probes += d[6] as u32;
            w.column_static_anchors += d[7] as u32;
            w.column_position_probes += d[8] as u32;
            w.column_position_pieces += d[9] as u32;
        }
        let range = d[0] as u32..d[1] as u32;
        for i in range.clone() {
            self.install(c.arena, i, d[4] != 0)
        }
        for i in range {
            let id = self.session.release(0, i).unwrap();
            if id != u32::MAX {
                c.arena.release(FragmentId(id))
            }
        }
        if d[23] != 0 {
            self.session.trim(0, d[0] as u32).unwrap();
        }
    }
    pub(super) fn entry(&mut self, c: &StepContext<'_>, i: u32) -> (OutOfFlow, bool) {
        let mut d = [0; 3];
        let exported = self.session.entry(0, i, &mut d).unwrap();
        let mut e = c.arena.get(self.content).out_of_flow[d[0] as usize].clone();
        e.static_position = point(&d[1..]);
        if let Some(cb) = &mut e.containing_block {
            cb.padding_box.x = cb.padding_box.x + self.metrics.start.x;
            cb.padding_box.y = cb.padding_box.y + self.metrics.start.y;
        }
        (e, exported)
    }
    fn placement(&mut self, i: u32, original: bool) -> PlacedChild {
        let mut row = [0; 3];
        self.session.placed(0, i, original, &mut row).unwrap();
        placed(&row)
    }
    fn column(&mut self, i: u32) -> Result<RecordedColumn, LayoutRefusal> {
        let mut r = [0; 4];
        let len = self.session.column(0, i, &mut r).unwrap();
        if len == u32::MAX {
            return Err(LayoutRefusal::UnsupportedSpace);
        }
        let next = if len != 0 {
            let mut bytes = vec![0; len as usize];
            if !self.session.encode(0, i, &mut bytes).unwrap() {
                return Err(LayoutRefusal::UnsupportedSpace);
            }
            Some(bytes)
        } else {
            None
        };
        let start = r[0].cast_unsigned();
        let end = start
            .checked_add(r[1].cast_unsigned())
            .ok_or(LayoutRefusal::UnsupportedSpace)?;
        let pieces = (start..end).map(|j| self.placement(j, true)).collect();
        Ok(RecordedColumn {
            pieces,
            next,
            start: U::from_raw(r[2]),
            reach: U::from_raw(r[3]),
        })
    }
    pub(super) fn publish(&mut self, c: &StepContext<'_>, d: &[i32]) -> Result<(), LayoutRefusal> {
        protocol(k::lc_host_check(21, 0, c.key.is_some()).unwrap());
        let s = c.tree.style(c.node);
        let size = LayoutSize {
            width: self.metrics.used(0, ZERO),
            height: U::from_raw(d[10]),
        };
        let children = (0..d[14] as u32)
            .map(|i| self.placement(i, false))
            .collect::<Vec<_>>();
        let mut content = ScrollContent::default();
        let reverse = s.writing.reversed_physical_axes();
        for i in 0..d[16] as u32 {
            let mut row = [0; 6];
            let mode = self.session.contribution(0, i, &mut row).unwrap();
            let r = rect(&row);
            let p = point(&row[4..]);
            match mode {
                0 => content.include(r, p),
                1 => content.include_in_flow(r, p, s.scrollport(size), reverse),
                2 => content.include_flow(
                    p,
                    LayoutSize {
                        width: r.width,
                        height: r.height,
                    },
                    LayoutSides::default(),
                    self.metrics.padding,
                    reverse,
                ),
                3 => content.shift_block(p.y),
                _ => unreachable!(),
            }
        }
        let scroll = content.finish(s, size, reverse);
        let overflow = scroll.as_deref().map_or_else(
            || content.border_overflow(size),
            |g| g.border_overflow(size),
        );
        let out_of_flow = (0..d[17] as u32)
            .filter_map(|i| {
                let (e, export) = self.entry(c, i);
                export.then_some(e)
            })
            .collect();
        let id = c.arena.insert(Fragment {
            node: c.node,
            key: c.key.unwrap(),
            size,
            baselines: bases(&d[19..]),
            children: children.into(),
            padding: self.metrics.padding,
            border: s.border,
            scroll,
            overflow,
            proof: if self.metrics.definite[1] {
                HeightProof::Definite
            } else {
                HeightProof::Measured
            },
            provisional: c.provisional,
            out_of_flow,
            ..Default::default()
        });
        self.session.publish(0, id.0).unwrap();
        let record = if d[18] != 0 {
            Some(ColumnRecord {
                node: c.node,
                content: self.content,
                column_width: self.width,
                block_size: U::from_raw(d[11]),
                columns: (0..d[15].cast_unsigned())
                    .map(|i| self.column(i))
                    .collect::<Result<_, _>>()?,
            })
        } else {
            None
        };
        c.arena.set_column_record(c.node, record);
        Ok(())
    }
}
