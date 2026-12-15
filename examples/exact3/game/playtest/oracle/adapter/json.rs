mod encode;
mod parse;
use self::encode::{
    encode_advance_with_observe, encode_json_scalar, encode_observation, format_error, format_ok,
    Wire,
};
use self::parse::{
    hex_decode, opt_u64, parse_filter, parse_inline_observe_spec, parse_mask, parse_stop, req,
    Json, Parser,
};
use crate::{
    ErrorPhase, LookFilter, PlaytestAdapter, PlaytestError, PlaytestSession, MAX_JSON_LINE_BYTES,
};
use exact_game_core::{Entity, Game, Owner, Player, PointerPhase, ViewId};

impl Wire {
    fn optional<T>(&mut self, x: Option<T>, add: impl FnOnce(&mut Self, T)) {
        self.flag(x.is_some());
        if let Some(value) = x {
            add(self, value);
        }
    }
    fn point(&mut self, pt: [f32; 2]) {
        for x in pt {
            self.0.extend(x.to_le_bytes());
        }
    }
}
pub fn handle_json_line<G: Game, A: PlaytestAdapter<G>>(
    s: &mut PlaytestSession<G, A>,
    line: &str,
) -> String {
    let parsed = if pt::pt_accept_line(line.len() as u64).unwrap() {
        Parser::parse(line)
    } else {
        Err(PlaytestError::LineTooLarge {
            bytes: line.len(),
            limit: MAX_JSON_LINE_BYTES,
        })
    };
    let obj = match parsed
        .as_ref()
        .map_err(Clone::clone)
        .and_then(|p| p.root().as_obj())
    {
        Ok(obj) => obj,
        Err(e) => return format_error(None, s.tick().0, &e, ErrorPhase::Parse, false, None),
    };
    let id = obj.get("id").map(encode_json_scalar);
    let mut changed = false;
    let mut failed = None;
    match dispatch(s, obj, &mut changed, &mut failed) {
        Ok(data) => format_ok(id.as_deref(), s.tick().0, &data),
        Err(e) => format_error(
            id.as_deref(),
            s.tick().0,
            &e,
            phase(&e, changed),
            changed,
            failed,
        ),
    }
}

fn phase(e: &PlaytestError, changed: bool) -> ErrorPhase {
    [ErrorPhase::Parse, ErrorPhase::Validate, ErrorPhase::Execute]
        [pt::pt_default_phase(e.parts().0, changed).unwrap() as usize]
}

fn dispatch<G: Game, A: PlaytestAdapter<G>>(
    s: &mut PlaytestSession<G, A>,
    o: Json,
    changed: &mut bool,
    failed: &mut Option<usize>,
) -> Result<String, PlaytestError> {
    struct Frame {
        state: [u64; 8],
        parts: Wire,
    }
    let mut stack: Vec<Frame> = Vec::new();
    let mut next = Some(o);
    let mut completed = None;
    loop {
        if let Some(item) = next.take() {
            *changed = false;
            *failed = None;
            let name = req(item, "op").and_then(|v| v.as_str("op"));
            let op = name
                .as_ref()
                .map(|name| pt::pt_dispatch(0, name.as_bytes()).unwrap());
            completed = Some(match op {
                Err(e) => Err(e.clone()),
                Ok(13) => {
                    let mut state = [0; 8];
                    let error = pt::pt_batch_open(o.t, o.s, item.p, &mut state).unwrap();
                    if error == 0 {
                        let mut parts = Wire::default();
                        parts.count(usize::try_from(state[2]).unwrap());
                        stack.push(Frame { state, parts });
                        continue;
                    }
                    let field = match error {
                        64 | 65 => "steps",
                        63 => "stop_on_error",
                        130 => item.at((state[6] >> 32) as u32).as_str("").unwrap(),
                        _ => "",
                    };
                    Err(parse::bad(error, field, 0))
                }
                Ok(0) => Err(parse::bad(75, name.unwrap(), 0)),
                Ok(tag) => leaf(s, item, tag, changed),
            });
        }
        let Some(frame) = stack.last_mut() else {
            return completed.unwrap();
        };
        let result = completed.take();
        let reply = pt::pt_batch_turn(
            o.t,
            result.is_some(),
            result.as_ref().is_some_and(Result::is_ok),
            *changed,
            &mut frame.state,
        )
        .unwrap();
        *changed = frame.state[5] != 0;
        match reply & 255 {
            1 => next = Some(o.at((reply >> 32) as u32)),
            2 | 3 => {
                let mut frame = stack.pop().unwrap();
                *failed = None;
                frame.parts.optional(
                    (reply == 2).then_some((
                        crate::ObserveMask(frame.state[6] as u32),
                        ViewId(frame.state[7] as u32),
                    )),
                    |w, (mask, view)| {
                        w.string(&encode_observation(&s.observe(
                            mask,
                            &LookFilter::default(),
                            view,
                        )));
                    },
                );
                completed = Some(Ok(frame.parts.render(21)));
            }
            4 => {
                stack.pop();
                *failed = Some((reply >> 32) as usize);
                completed = result;
            }
            19 | 20 => {
                let mut part = Wire::default();
                match result.unwrap() {
                    Ok(data) => part.string(&data),
                    Err(e) => {
                        let applied = reply & 1024 != 0;
                        part.string(e.code());
                        part.string(phase(&e, applied).as_str());
                        part.flag(applied);
                        part.string(&e.to_string());
                    }
                }
                frame.parts.string(&part.render((reply & 255) as u32));
            }
            _ => unreachable!(),
        }
    }
}

fn leaf<G: Game, A: PlaytestAdapter<G>>(
    s: &mut PlaytestSession<G, A>,
    o: Json,
    op: u32,
    changed: &mut bool,
) -> Result<String, PlaytestError> {
    let mut mask = None;
    let mut view = ViewId(0);
    let mut filter = LookFilter::default();
    let mut ticks = 0;
    let mut inline = None;
    let mut stop = None;
    let mut key = "";
    let mut bytes = vec![];
    let mut baseline = None;
    let mut actions = vec![];
    let (mut x, mut y) = (0, 0);
    let mut readers = pt::pt_operands(op).unwrap();
    while readers != 0 {
        match readers & 255 {
            1 => mask = Some(parse_mask(o)?),
            2 => view = ViewId(opt_u64(o, "view", 0)? as u32),
            3 => filter = parse_filter(o)?,
            4 => ticks = req(o, "ticks")?.as_u64("ticks")?,
            5 => inline = parse_inline_observe_spec(o)?,
            6 => stop = Some(parse_stop(req(o, "stop")?)?),
            7 => ticks = opt_u64(o, "max_ticks", s.max_step_budget())?,
            8 => key = req(o, "name")?.as_str("name")?,
            9 => bytes = crate::base64_decode(req(o, "capsule_b64")?.as_str("capsule_b64")?)?,
            10 => {
                baseline = o
                    .get("baseline_capsule_b64")
                    .map(|v| crate::base64_decode(v.as_str("baseline_capsule_b64")?))
                    .transpose()?
            }
            11 => bytes = crate::base64_decode(req(o, "save_b64")?.as_str("save_b64")?)?,
            12 => ticks = opt_u64(o, "ticks", 0)?,
            13 => {
                if let Some(a) = o.get("actions") {
                    for item in a.as_arr("actions")? {
                        actions.push(item.as_str("actions[]")?.to_owned());
                    }
                }
            }
            14 => {
                baseline = o
                    .get("baseline_save_b64")
                    .filter(|v| !v.is_null())
                    .map(|v| crate::base64_decode(v.as_str("baseline_save_b64")?))
                    .transpose()?
            }
            15 => x = req(o, "x")?.as_u64("x")? as u32,
            16 => y = req(o, "y")?.as_u64("y")? as u32,
            _ => unreachable!(),
        }
        readers >>= 8;
    }
    let mut w = Wire::default();
    let kind = match op {
        1 => {
            let mask = mask.unwrap();
            *changed = pt::pt_destructive(mask.0).unwrap();
            return Ok(encode_observation(&s.observe(mask, &filter, view)));
        }
        2 | 3 => {
            let out = if op == 2 {
                s.step(ticks)?
            } else {
                s.run_until(&stop.unwrap(), ticks)?
            };
            *changed = pt::pt_changed_command(op).unwrap();
            return Ok(encode_advance_with_observe(s, &out, inline));
        }
        4 => input(s, o, &mut w)?,
        5 | 6 => {
            let tick = if op == 5 {
                s.save_checkpoint(key)?
            } else {
                s.restore_checkpoint(key)?
            };
            w.string(key);
            w.number(tick.0);
            op + 1
        }
        7 => {
            let bytes = s.export_drive_bytes()?;
            crate::clock::field(&mut w.0, &bytes);
            w.number(bytes.len() as u64);
            8
        }
        8 | 9 => {
            let bytes = if op == 8 {
                s.save_bytes()
            } else {
                s.export_capsule_bytes()?
            };
            w.string(&crate::base64_encode(&bytes));
            w.number(bytes.len() as u64);
            if op == 8 {
                w.number(s.world_hash());
            }
            op + 1
        }
        10 => {
            let r = match baseline {
                Some(base) => s.compare_capsule_bytes(&base, &bytes)?,
                None => s.replay_capsule_bytes(&bytes)?,
            };
            w.flag(r.matched);
            w.number(r.end_tick);
            w.number(r.final_hash);
            w.optional(r.baseline_hash, Wire::number);
            w.optional(r.first_divergence_tick, Wire::number);
            w.optional(r.detail.as_deref(), Wire::string);
            11
        }
        11 => {
            let r = s.verify_held_save(&bytes, ticks, &actions, baseline.as_deref())?;
            w.string(r.outcome.as_str());
            w.optional(r.refusal.as_deref(), Wire::string);
            w.number(r.end_tick);
            w.number(r.world_hash);
            w.flag(r.identity_changed);
            w.optional(r.world_hash_matched, Wire::flag);
            w.optional(r.first_difference.as_deref(), Wire::string);
            w.string(&crate::base64_encode(&r.candidate_save));
            12
        }
        12 => {
            let r = s.pick_pixel(x, y, view)?;
            w.number(r.x.into());
            w.number(r.y.into());
            w.optional(r.id, |w, x| w.number(x.into()));
            w.optional(r.owner.as_ref(), Wire::owner);
            w.optional(r.producer.as_deref(), Wire::string);
            w.optional(r.opaque, Wire::flag);
            13
        }
        _ => unreachable!(),
    };
    *changed = pt::pt_changed_command(op).unwrap();
    Ok(w.render(kind))
}

fn input_error(o: Json, d: &[u64]) -> PlaytestError {
    let code = (d[0] & 255) as u32;
    if code > 20 {
        return crate::gestures::flick_error(code - 20);
    }
    let mut dst = vec![0; o.s.len() + 96];
    let n = pt::pt_input_detail(o.s, d, &mut dst).unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    PlaytestError::InvalidJson(String::from_utf8(dst).unwrap())
}
fn input<G: Game, A: PlaytestAdapter<G>>(
    s: &mut PlaytestSession<G, A>,
    o: Json,
    w: &mut Wire,
) -> Result<u32, PlaytestError> {
    let mut d = [0; 64];
    let code = pt::pt_input_request(o.t, o.s, o.p, &mut d).unwrap();
    let player = Player(d[2] as u8);
    let id = (d[31] & 8 != 0).then(|| o.text(d[3]));
    let f = |i: usize| f32::from_bits(d[i] as u32);
    let point = |i: usize| [f(i), f(i + 32)];
    let owner = Owner::Entity(Entity {
        index: d[22] as u32,
        generation: d[54] as u32,
    });
    let view = ViewId(d[11] as u32);
    let size = [d[12] as u32, d[13] as u32];
    let release = d[21] != 0;
    match code {
        0 => return Err(input_error(o, &d)),
        1 => s.press_leased(player, o.text(d[4]), id)?,
        2 => s.release_leased(player, o.text(d[4]), id)?,
        3 => {
            w.number(s.release_all_leased(player, id)? as u64);
            return Ok(14);
        }
        4 => {
            let r = s.reset_input(player)?;
            w.number(r.canceled_pointers as u64);
            w.number(r.released_actions as u64);
            w.optional(r.retired_gesture.as_deref(), Wire::string);
            return Ok(15);
        }
        5 => s.tap_leased(player, o.text(d[4]), d[5], id)?,
        6 => s.axis_leased(player, o.text(d[6]), point(7), id)?,
        7 => {
            let phase = [
                PointerPhase::Down,
                PointerPhase::Move,
                PointerPhase::Up,
                PointerPhase::Cancel,
            ][d[26] as usize - 1];
            s.pointer_leased(player, view, phase, f(9), f(10), size, f(14), id)?;
        }
        8 => s.drag_leased(player, view, point(15), point(16), d[17], size, f(14), id)?,
        9 => {
            s.flick_leased(
                player,
                view,
                point(15),
                point(16),
                d[17],
                release,
                size,
                f(14),
                id,
            )?;
            w.number(d[17]);
            w.point(point(16));
            return Ok(16);
        }
        10 => s.detent_drag_leased(
            player,
            view,
            point(15),
            point(16),
            d[17],
            d[5],
            release,
            size,
            f(14),
            id,
        )?,
        11 => {
            s.longpress_leased(player, view, point(23), d[5], release, size, f(14), id)?;
            w.point(point(23));
            return Ok(17);
        }
        12 => {
            w.point(s.click_owner_leased(player, &owner, view, d[5], id)?);
            return Ok(18);
        }
        13 => s.message_leased(player, o.text(d[24]), hex_decode(o.text(d[25]))?, id)?,
        14 => {
            w.point(s.longpress_owner_leased(player, &owner, view, d[5], release, id)?);
            return Ok(17);
        }
        _ => unreachable!(),
    }
    Ok(5)
}
