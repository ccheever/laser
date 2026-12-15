pub(crate) fn check(c: &Component, root: bool, sc: &Scope, sh: &Shapes, sink: &mut Sink) {
    for (i, op) in super::plan(
        if root { 1 } else { 2 },
        c.sequences
            .iter()
            .map(|t| (t.gate.is_some(), t.key.is_some())),
    ) {
        let q = &c.sequences[i];
        match op {
            4 => {
                if let Err(e) = play(q, sc, sh) {
                    sink.push(e)
                }
            }
            5 => sink.push(TypeError {
                id: "type-child-resource",
                message: super::text(super::k::ct_calls_guard, &[5], &c.name, &q.name, "", "").1,
                span: q.span,
            }),
            _ => super::gate(
                op,
                q.gate.as_ref(),
                q.key.as_ref(),
                "sequence",
                sc,
                sh,
                sink,
            ),
        }
    }
}

fn play(q: &contract_syntax::Sequence, sc: &Scope, sh: &Shapes) -> Result<(), TypeError> {
    let mut x = crate::ca_input::Tape::seq(q, sh);
    loop {
        let (code, message) = super::text(super::k::ct_calls_play, &x.p, &x.a, "", "", "");
        if code == 0 {
            return Ok(());
        }
        if code >> 31 == 1 {
            let i = (code & 0x7fffffff) as usize;
            let e = if i == 0 {
                &q.tracks
            } else {
                &q.options[i - 1].1
            };
            x.reply(i, &infer(e, sc, sh)?);
            continue;
        }
        let i = ((code - 1) / 2) as usize;
        let span = if i == 0 {
            q.tracks.span()
        } else if code & 1 == 1 {
            q.options[i - 1].1.span()
        } else {
            q.options[i - 1].2
        };
        return Err(TypeError {
            id: "type-sequence-play",
            message,
            span,
        });
    }
}
