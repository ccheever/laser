use crate::{LowerError, Lowerer, err_one, pack::Pack};
use contract_syntax::{Expr, Sequence, Task};
use contract_types::Scope;
use exact_plan::{SequencesRow, Value};

impl Lowerer<'_> {
    pub(crate) fn timers(&mut self, tasks: &[Task], scope: &Scope) -> Result<(), Vec<LowerError>> {
        for t in tasks {
            let mut p = Pack::default();
            p.actions(self.root);
            let start = p.rows.len();
            p.options(t);
            let bits = match &t.timer.0 {
                Expr::Number(x, _) => Some(x.to_bits()),
                _ => None,
            };
            let mut row = [0; 8];
            let reason = cl_ffi::cl_declare_timers(
                &p.data,
                &p.rows[..start],
                &p.rows[start..],
                t.timer.1.as_bytes(),
                t.kind as u32,
                bits.is_some(),
                bits.unwrap_or(0),
                t.gate.is_some(),
                t.key.is_some(),
                &mut row,
            )
            .unwrap();
            if reason != 0 {
                let (id, span) = match reason {
                    1 => ("lower-change-task", t.span),
                    2 => ("lower-timer-literal", t.timer.2),
                    3 => ("lower-timer-interval", t.timer.2),
                    4 => ("lower-timer-wait", t.options[row[0] as usize].2),
                    5 => ("lower-timer-wait", t.timer.2),
                    u32::MAX => panic!("called `Option::unwrap()` on a `None` value"),
                    _ => unreachable!(),
                };
                let mut text = [0; 1024];
                let n = cl_ffi::cl_sources_timer_message(
                    reason,
                    t.kind as u32,
                    bits.unwrap_or(0),
                    &mut text,
                )
                .unwrap();
                return Err(err_one(
                    id,
                    std::str::from_utf8(&text[..n as usize]).unwrap(),
                    span,
                ));
            }
            let a = self.actions[row[0] as usize];
            let id = match row[1] {
                3 => self.b.change_task(a),
                2 => self.b.frame_timer(a),
                k => self.b.timer(row[2], a, k == 1),
            };
            self.b
                .set_timer_wait(id, row[3].try_into().unwrap(), row[4]);
            self.b.set_timer_tolerance(id, row[5]);
            self.b.set_timer_name(id, &t.name);
            let mut codes = [None; 2];
            for i in 0..2 {
                codes[i] = match row[i + 6] {
                    0 => None,
                    2 => Some(self.b.constant(&Value::Bool(true))),
                    _ => Some(
                        self.expr_code([&t.gate, &t.key][i].as_ref().unwrap(), scope, 0)
                            .map_err(|e| vec![e])?,
                    ),
                };
            }
            self.b.set_timer_gate(id, codes[0], codes[1]);
        }
        Ok(())
    }
    pub(crate) fn sequences(
        &mut self,
        sequences: &[Sequence],
        scope: &Scope,
    ) -> Result<(), Vec<LowerError>> {
        for q in sequences {
            let mut p = Pack::default();
            p.actions(self.root);
            let start = p.rows.len();
            for (k, _, _) in &q.options {
                let r = p.text(k);
                p.rows.extend(r);
            }
            let ended = q.ended.as_ref().map(|(n, _)| n.as_str());
            let mut row = [0; 11];
            let status = cl_ffi::cl_sequences(
                &p.data,
                &p.rows[..start],
                &p.rows[start..],
                ended.unwrap_or("").as_bytes(),
                ended.is_some(),
                q.gate.is_some(),
                q.key.is_some(),
                &mut row,
            )
            .unwrap();
            if status == u32::MAX {
                panic!("called `Option::unwrap()` on a `None` value");
            }
            assert_eq!(status, 0);
            let mut codes = Vec::new();
            for &op in &row[..8] {
                let e = match op {
                    0 => q.gate.as_ref(),
                    1 => q.key.as_ref(),
                    2 => Some(&q.tracks),
                    n => q.options.get((n - 3) as usize).map(|v| &v.1),
                };
                let c = if let Some(e) = e {
                    self.expr_code(e, scope, 0).map_err(|e| vec![e])?
                } else {
                    self.b.constant(&match u32::MAX - op {
                        0 => Value::Bool(true),
                        1 => Value::Number(120.0),
                        2 => Value::Number(0.0),
                        3 => Value::list(vec![]),
                        4 => Value::str(""),
                        _ => unreachable!(),
                    })
                };
                codes.push(c);
            }
            let name = self.b.str(&q.name);
            self.b.sequence(SequencesRow {
                name,
                gated: row[9] != 0,
                keyed: row[10] != 0,
                gate: codes[0],
                key: codes[1],
                tracks: codes[2],
                bpm: codes[3],
                from: codes[4],
                count_in: codes[5],
                clock: codes[6],
                clock_out: codes[7],
                ended: self.actions.get(row[8] as usize).copied(),
            });
        }
        Ok(())
    }
}
