// Only the K cursor publishes a slot or retires a payload.
#[derive(Default)]
struct Inbox {
    cursor: gp_engine::gp_Inbox,
    rows: Vec<gp_engine::gp_Message>,
    bytes: Vec<u8>,
}
impl Inbox {
    fn is_empty(&self) -> bool {
        self.cursor.count == 0
    }

    fn clear(&mut self) {
        assert!(gp_engine::gp_forget(&mut self.cursor).unwrap());
    }

    fn push(&mut self, r: Reply) {
        use ReplyBody::*;
        let (tag, id, a, b, c, data): (u32, u64, u32, u32, u32, &[u8]) = match &r.body {
            Committed => (0, 0, 0, 0, 0, &[]),
            Fault {
                command_index,
                reason,
            } => (
                1,
                0,
                command_index.is_some() as u32,
                command_index.unwrap_or_default(),
                0,
                reason.as_bytes(),
            ),
            Readback {
                id,
                width,
                height,
                format,
                bytes,
            } => (2, *id, *width, *height, format.clone() as u32, bytes),
            PipelineReady(h) => (3, 0, h.index, h.generation, 0, &[]),
            PassTime { pass, nanos } => (
                4,
                nanos.unwrap_or_default(),
                *pass,
                nanos.is_some() as u32,
                0,
                &[],
            ),
            DeviceLost { generation } => (5, 0, *generation, 0, 0, &[]),
            Refused(e) => (6, 0, e.command_index, 0, 0, e.reason.as_bytes()),
            #[cfg(not(target_arch = "wasm32"))]
            PresentSkipped { surface } => (7, 0, surface.0, 0, 0, &[]),
            Presentation(d::Presentation::Presented { at }) => (8, *at, 0, 0, 0, &[]),
            Presentation(d::Presentation::PresentSkipped) => (8, 0, 1, 0, 0, &[]),
            Presentation(d::Presentation::NotReported) => (8, 0, 2, 0, 0, &[]),
            BufferReadback { id, bytes } => (9, *id, 0, 0, 0, bytes),
        };
        let row = gp_engine::gp_Message {
            submission: r.submission.0,
            generation: r.generation,
            tag,
            id,
            a,
            b,
            c,
            ..Default::default()
        };
        self.bytes.resize(self.cursor.size as usize + data.len(), 0);
        self.rows
            .resize(self.cursor.count as usize + 1, Default::default());
        let slot = self.cursor.count;
        assert_eq!(
            gp_engine::gp_enqueue(
                &mut self.cursor,
                &mut self.rows[slot as usize],
                &row,
                &mut self.bytes,
                data
            )
            .unwrap(),
            slot
        );
    }

    fn drain(&mut self) -> Vec<Reply> {
        use Format::*;
        use ReplyBody::*;
        let mut result = Vec::with_capacity(self.cursor.count as usize);
        let mut r = gp_engine::gp_Message::default();
        while gp_engine::gp_dequeue(&mut self.cursor, &self.rows, &mut r).unwrap() {
            let at = r.start as usize;
            let data = &self.bytes[at..at + r.size as usize];
            let text = || std::str::from_utf8(data).unwrap().to_owned();
            let body = match r.tag {
                0 => Committed,
                1 => Fault {
                    command_index: (r.a != 0).then_some(r.b),
                    reason: text(),
                },
                2 => Readback {
                    id: r.id,
                    width: r.a,
                    height: r.b,
                    format: [
                        Rgba8Unorm,
                        Rgba8UnormSrgb,
                        Bgra8Unorm,
                        Bgra8UnormSrgb,
                        Depth32Float,
                        R8Unorm,
                        Rgba16Float,
                        Rg16Float,
                        R32Uint,
                        R32Float,
                        Astc4x4Unorm,
                        Astc4x4UnormSrgb,
                        Astc8x8Unorm,
                        Astc8x8UnormSrgb,
                        Bc7RgbaUnorm,
                        Bc7RgbaUnormSrgb,
                    ][r.c as usize]
                        .clone(),
                    bytes: data.to_vec(),
                },
                3 => PipelineReady(Handle::new(r.a, r.b)),
                4 => PassTime {
                    pass: r.a,
                    nanos: (r.b != 0).then_some(r.id),
                },
                5 => DeviceLost { generation: r.a },
                6 => Refused(d::Refusal {
                    command_index: r.a,
                    reason: text(),
                }),
                #[cfg(not(target_arch = "wasm32"))]
                7 => PresentSkipped {
                    surface: d::SurfaceId(r.a),
                },
                8 => Presentation(match r.a {
                    0 => d::Presentation::Presented { at: r.id },
                    1 => d::Presentation::PresentSkipped,
                    2 => d::Presentation::NotReported,
                    _ => unreachable!(),
                }),
                9 => BufferReadback {
                    id: r.id,
                    bytes: data.to_vec(),
                },
                _ => unreachable!(),
            };
            result.push(Reply {
                submission: SubmissionId(r.submission),
                generation: r.generation,
                body,
            });
        }
        result
    }
}
