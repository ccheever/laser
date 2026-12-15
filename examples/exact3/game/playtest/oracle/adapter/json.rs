mod encode;
mod parse;
use self::encode::{
    encode_advance_with_observe, encode_json_scalar, encode_observation, format_error, format_ok, Wire,
};
use self::parse::{
    hex_decode, opt_u64, parse_filter, parse_inline_observe_spec, parse_mask, parse_stop, req, Json,
    Parser,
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
        Err(e) => format_error(id.as_deref(), s.tick().0, &e, phase(&e, changed), changed, failed),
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
    let name = req(o, "op")?.as_str("op")?;
    let op = pt::pt_dispatch(0, name.as_bytes()).unwrap();
    let mut w = Wire::default();
    let kind = match op {
        1 => {
            let mask = parse_mask(o)?;
            let view = ViewId(opt_u64(o, "view", 0)? as u32);
            let filter = parse_filter(o)?;
            *changed = pt::pt_destructive(mask.0).unwrap();
            return Ok(encode_observation(&s.observe(mask, &filter, view)));
        }
        2 | 3 => {
            let (out, inline) = if op == 2 {
                let ticks = req(o, "ticks")?.as_u64("ticks")?;
                let inline = parse_inline_observe_spec(o)?;
                (s.step(ticks)?, inline)
            } else {
                let stop = parse_stop(req(o, "stop")?)?;
                let max = opt_u64(o, "max_ticks", s.max_step_budget())?;
                let inline = parse_inline_observe_spec(o)?;
                (s.run_until(&stop, max)?, inline)
            };
            *changed = true;
            return Ok(encode_advance_with_observe(s, &out, inline));
        }
        4 => input(s, o, &mut w)?,
        5 | 6 => {
            let key = req(o, "name")?.as_str("name")?;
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
            let candidate = crate::base64_decode(req(o, "capsule_b64")?.as_str("capsule_b64")?)?;
            let r = match o.get("baseline_capsule_b64") {
                Some(v) => s.compare_capsule_bytes(
                    &crate::base64_decode(v.as_str("baseline_capsule_b64")?)?,
                    &candidate,
                )?,
                None => s.replay_capsule_bytes(&candidate)?,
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
            let held = crate::base64_decode(req(o, "save_b64")?.as_str("save_b64")?)?;
            let ticks = opt_u64(o, "ticks", 0)?;
            let mut actions = vec![];
            if let Some(a) = o.get("actions") {
                for item in a.as_arr("actions")? {
                    actions.push(item.as_str("actions[]")?.to_owned());
                }
            }
            let baseline = match o.get("baseline_save_b64") {
                Some(v) if !v.is_null() => Some(crate::base64_decode(v.as_str("baseline_save_b64")?)?),
                _ => None,
            };
            let r = s.verify_held_save(&held, ticks, &actions, baseline.as_deref())?;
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
            let x = req(o, "x")?.as_u64("x")? as u32;
            let y = req(o, "y")?.as_u64("y")? as u32;
            let r = s.pick_pixel(x, y, ViewId(opt_u64(o, "view", 0)? as u32))?;
            w.number(r.x.into());
            w.number(r.y.into());
            w.optional(r.id, |w, x| w.number(x.into()));
            w.optional(r.owner.as_ref(), Wire::owner);
            w.optional(r.producer.as_deref(), Wire::string);
            w.optional(r.opaque, Wire::flag);
            13
        }
        13 => {
            let steps = req(o, "steps")?.as_arr("steps")?;
            let stop = o
                .get("stop_on_error")
                .map(|v| v.as_bool("stop_on_error"))
                .transpose()?
                .unwrap_or(true);
            let inline = parse_inline_observe_spec(o)?;
            for item in &steps {
                item.as_obj()?;
            }
            w.count(steps.len());
            for (i, item) in steps.into_iter().enumerate() {
                let mut applied = false;
                let result = dispatch(s, item, &mut applied, &mut None);
                let state = pt::pt_batch(*changed, applied, result.is_ok(), stop, i as u32).unwrap();
                *changed = state & 1 != 0;
                let mut part = Wire::default();
                let tag = match result {
                    Ok(data) => {
                        part.string(&data);
                        19
                    }
                    Err(e) => {
                        if state & 2 != 0 {
                            *failed = Some((state >> 32) as usize - 1);
                            return Err(e);
                        }
                        part.string(e.code());
                        part.string(phase(&e, state & 4 != 0).as_str());
                        part.flag(state & 4 != 0);
                        part.string(&e.to_string());
                        20
                    }
                };
                w.string(&part.render(tag));
            }
            w.optional(inline, |w, (mask, view)| {
                *changed |= pt::pt_destructive(mask.0).unwrap();
                w.string(&encode_observation(&s.observe(
                    mask,
                    &LookFilter::default(),
                    view,
                )));
            });
            return Ok(w.render(21));
        }
        _ => return Err(PlaytestError::InvalidJson(format!("unknown op '{name}'"))),
    };
    *changed = pt::pt_changed_command(op).unwrap();
    Ok(w.render(kind))
}

fn input_error(o: Json, d: &[u64]) -> PlaytestError {
    use PlaytestError::*;
    let index = (d[0] >> 8) as u32;
    let key = if index == 0 {
        ""
    } else {
        crate::types::name(2, index - 1)
    };
    InvalidJson(match d[0] & 255 {
        1 => format!("{key} must be a bool"),
        3 => format!("{key} must be a finite number"),
        4 => format!("{key} must be a string"),
        7 => format!("{key} must be a non-negative integer"),
        10 => format!("missing '{key}'"),
        11 => format!("{key} must be an array"),
        12 if index == 22 => "entity must be [index, generation]".into(),
        12 if index == 7 => "axis value must be a 2-element array [x, y]".into(),
        12 => format!("{key} must be a 2-element array [x, y]"),
        n @ 13..=14 if index == 22 => format!("entity[{}] must be a non-negative integer", n - 13),
        n @ 13..=14 if index == 7 => format!("value[{}] must be a finite number", n - 13),
        13 | 14 => format!("{key} must be a finite number"),
        15 => format!("player {} out of u8 range", d[2]),
        16 => format!("unknown input kind '{}'", o.text(d[1])),
        17 => format!("unknown phase '{}'", o.text(d[8])),
        n => return crate::gestures::flick_error((n - 20) as u32),
    })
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
