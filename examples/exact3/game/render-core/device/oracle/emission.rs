// The typed sink resolves command arguments on demand. The nibble order,
// including hook invocation, comes from rc_emit_queue.
impl Emit<'_> {
    pub fn set_scissor(&mut self, rect: &Rect) {
        self.w.push(Command::SetScissor(rect.clone()));
    }

    fn bind_batch<const FIXED: bool>(
        &mut self, pipeline: u32, geometry: u32,
    ) -> [Handle<BindGroup>; 2] {
        let (core, mut own) = self.made.groups.expect("prepared");
        let mask = k::rc_emit_bind(&mut self.bound, pipeline, geometry).unwrap();
        let pipe = self.pipelines.get(pipeline as usize);
        let mesh = self.made.geometry.get(geometry as usize);
        let mut q = k::rc_emit_queue(mask, FIXED, self.made.extra.is_some(),
            pipe.is_some_and(|p| p.inputs.is_some()), mesh.is_some_and(|m| m.1.is_some())).unwrap();
        while q != 0 {
            match q & 15 {
                1 => {
                    let extra = self.made.extra.as_ref().unwrap();
                    own = (extra.pick)(extra, self.view);
                }
                2 => self.w.push(Command::SetBindGroup(0, core[self.now])),
                3 => self.w.push(Command::SetBindGroup(PRODUCER_GROUP, own)),
                4 => self.w.push(Command::SetPipeline(pipe.unwrap().handle)),
                5 => {
                    let (inputs, _) = self.made.input(
                        self.view, pipeline,
                        #[cfg(debug_assertions)]
                        self.sampling_bind_comparisons,
                    ).expect("prepared sampling inputs");
                    self.w.push(Command::SetBindGroup(INPUT_GROUP, *inputs));
                }
                6 => {
                    let (vertices, size) = mesh.unwrap().0;
                    self.w.push(Command::SetVertexBuffer(0, vertices, 0, size));
                }
                7 => {
                    let (handle, format, size) = mesh.unwrap().1.unwrap();
                    self.w.push(Command::SetIndexBuffer(handle, format, 0, size));
                }
                _ => unreachable!(),
            }
            q >>= 4;
        }
        core
    }

    fn draw_span(
        &mut self, core: [Handle<BindGroup>; 2], indexed: bool,
        (first, count, base): (u32, u32, i32), (start, end): (u32, u32),
    ) {
        let request = k::rc_emit_request(start, indexed).unwrap();
        let scratch = if request & 4 != 0 {
            self.zero_base.find(self.producer, start, end)
        } else { None };
        let mut dst = [0; 4];
        match k::rc_emit_draw(&mut self.bound, indexed, first, count, base as u32,
            start, end, scratch.is_some(), &mut dst).unwrap() {
            0 => (),
            1 => self.w.push(Command::SetBindGroup(0, scratch.unwrap())),
            2 => self.w.push(Command::SetBindGroup(0, core[self.now])),
            _ => unreachable!(),
        }
        let elements = Span { start: dst[0], end: dst[1] };
        let instances = Span { start: dst[2], end: dst[3] };
        self.w.commands.push(match request & 3 {
            2 => Command::Draw(elements, instances),
            3 => Command::DrawIndexed(elements, base, instances),
            _ => unreachable!(),
        });
    }

    #[inline(never)]
    pub fn batch<const FIXED: bool>(
        &mut self, pipeline: u32, geometry: u32, indexed: bool,
        range: (u32, u32, i32), spans: &[(u32, u32)],
    ) {
        let n = spans.len() as u64;
        let mut cursor = k::rc_emit_batch(n, n, 0, true).unwrap();
        if cursor.bind == 0 { return; }
        let core = self.bind_batch::<FIXED>(pipeline, geometry);
        loop {
            let i = k::rc_emit_pull(&mut cursor).unwrap();
            if i == u64::MAX { return; }
            self.draw_span(core, indexed, range, spans[i as usize]);
        }
    }

    #[allow(clippy::too_many_arguments)]
    #[inline(never)]
    pub fn batch_clipped<const FIXED: bool>(
        &mut self, pipeline: u32, geometry: u32, indexed: bool,
        range: (u32, u32, i32), spans: &[(u32, u32)], clips: &[u16],
        scissor: impl Fn(u16) -> Option<Rect>, full: &Rect, current_clip: &mut u16,
        ignore_clip: bool,
    ) -> u64 {
        let mut cursor = k::rc_emit_batch(spans.len() as u64, clips.len() as u64,
            *current_clip as u32, ignore_clip).unwrap();
        if cursor.bind == 0 { return cursor.draws; }
        let core = self.bind_batch::<FIXED>(pipeline, geometry);
        loop {
            let i = k::rc_emit_pull(&mut cursor).unwrap();
            if i == u64::MAX { return cursor.draws; }
            let clip = clips[i as usize];
            let rect = if k::rc_emit_scissor(&cursor, clip as u32).unwrap() {
                scissor(clip)
            } else { None };
            let action = k::rc_emit_clip(cursor.current, clip as u32,
                cursor.ignore != 0, rect.is_some()).unwrap();
            if !k::rc_emit_submit(&mut cursor, action, clip as u32).unwrap() { continue; }
            match action {
                1 => (),
                2 => self.set_scissor(full),
                3 => self.w.push(Command::SetScissor(rect.unwrap())),
                _ => unreachable!(),
            }
            *current_clip = cursor.current as u16;
            self.draw_span(core, indexed, range, spans[i as usize]);
        }
    }
}
