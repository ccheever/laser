use super::{Abandoned, Books, Entry, State};
use crate::api::Op;
use crate::api::{Absent, Excluded, Noded};
use crate::api::{Cited, Commit, Handler, How, Input, Issued, Range, Recorded};
use crate::api::{Refused, Requested, Settled, Stated, Why, Written};
use crate::state::MountKey;
use crate::{Provenance, Resolved};
use exact_core_engine::{Declaration, Detail};
use exact_engine_api::{Cause, Event, Mounted, Question, Reply, Turn, Verdict};

use crate::abandoned::AbandonedLookup;
use ses_bindings as k;
pub(super) fn message(kind: u32, value: u64, generation: u64, a: &str, b: &str, c: &str) -> String {
    let mut bytes = vec![0; 128];
    loop {
        let size = usize::try_from(
            k::ses_history_message(
                kind,
                value,
                generation,
                a.as_bytes(),
                b.as_bytes(),
                c.as_bytes(),
                &mut bytes,
            )
            .unwrap(),
        )
        .unwrap();
        if size <= bytes.len() {
            bytes.truncate(size);
            return String::from_utf8(bytes).unwrap();
        }
        bytes.resize(size, 0);
    }
}

fn label_text(kind: u32, value: u64, a: &str) -> String {
    message(kind, value, 0, a, "", "")
}

// RECORD LOANS
const PAGE: usize = 256;
const TEXT_PAGE: usize = 65536;
impl<E: crate::Carries + Resolved + Provenance> State<E> {
    fn between_rows(&self, start: usize, end: usize) -> Vec<k::SesBetween> {
        let page = &self.between[start..end];
        let mut rows = vec![k::SesBetween::default(); page.len()];
        for (i, (at, entry)) in page.iter().enumerate() {
            entry.capture(*at, i as u32, &mut rows);
        }
        rows
    }
    pub(super) fn record(&self, range: &Range) -> Result<Vec<Recorded>, Refused> {
        let (tag, n, cursor) = match range {
            Range::Last => (0, self.journal.len(), self.between.len()),
            Range::Since(None) => (2, 0, 0),
            Range::At(key) | Range::Since(Some(key)) => {
                let (n, k, _) = self.located(key)?;
                (if matches!(range, Range::At(_)) { 1 } else { 2 }, n, k)
            }
        };
        let start = n.saturating_sub(1);
        let turns = self.engine.turns(start as u64);
        let mut records = Vec::new();
        let mut project = |i: usize, c: usize, kind: u32| {
            if kind == 11 {
                if let Some(t) = turns.get(i - start) {
                    records.push(self.recorded(i, t, c));
                }
                return;
            }
            let op = self.between[c - 1].1.call().unwrap();
            let input = match (kind, op) {
                (0, Op::Studio { op, .. }) => Input::Studio(op.clone()),
                (8, Op::Sync(Question::SetToken { name, .. })) => Input::Edit {
                    token: name.clone(),
                },
                (
                    9,
                    Op::SetStyle {
                        test_id,
                        property,
                        value,
                    },
                ) => Input::Style {
                    target: test_id.clone(),
                    property: property.clone(),
                    value: value.clone(),
                },
                _ => unreachable!(),
            };
            let prior = i.checked_sub(start + 1).and_then(|j| turns.get(j));
            records.push(Recorded {
                turn: i as u64,
                checkpoint: self.checkpoint_at(i, c),
                input,
                arrival: None,
                handler: Handler::Absent,
                writes: vec![],
                issued: vec![],
                cancelled: vec![],
                completed: None,
                commit: Commit::Accepted,
                url: prior.map(|p| p.url.clone()).unwrap_or_default(),
                revisions: prior
                    .and_then(|p| self.revisions.get(p.index as usize))
                    .copied()
                    .unwrap_or_default(),
                mounted: vec![],
                unmounted: vec![],
            });
        };
        let length = self.journal.len();
        let count = self.between.len();
        if length <= PAGE && count <= PAGE && turns.len() <= length - start {
            let entries = self.between_rows(0, count);
            let mut rows =
                vec![k::SesHistoryRow::default(); if tag == 2 { length - n + count } else { 1 }];
            let used = k::ses_record(
                tag,
                n as u32,
                cursor as u32,
                length as u32,
                count as u32,
                &entries,
                &mut rows,
            )
            .unwrap();
            for row in &rows[..usize::try_from(used).unwrap()] {
                project(row.rank as usize, row.cursor as usize, row.kind);
            }
        } else {
            // Rust visits an inclusive final journal position if the engine
            // has an extra turn. Missing turns never hide intervening edits.
            let limit = length
                .saturating_add(1)
                .min(start.saturating_add(turns.len()));
            let mut scan = k::SesHistoryScan {
                tag,
                rank: n as u64,
                cursor: cursor as u64,
                limit: limit as u64,
                ..Default::default()
            };
            let mut rows = vec![k::SesHistoryWideRow::default(); PAGE];
            let mut base = 0;
            loop {
                let end = (base + PAGE).min(count);
                let page = self.between_rows(base, end);
                loop {
                    let used = k::ses_history_window(&mut scan, &page, end == count, &mut rows)
                        .unwrap() as usize;
                    for r in &rows[..used] {
                        project(r.rank as usize, r.cursor as usize, r.kind);
                    }
                    if used < rows.len() {
                        break;
                    }
                }
                if end == count {
                    break;
                }
                base = end;
            }
        }
        Ok(records)
    }

    fn recorded(&self, i: usize, t: &Turn, c: usize) -> Recorded {
        let d = self.engine.detail(t.index).unwrap_or_default();
        let (input, handler) = self.input(i, &t.cause, &d);
        let delivered = match t.cause {
            Cause::Deliver(ticket) => Some(ticket),
            _ => None,
        };
        let r = k::ses_history_commit(t.verdict as u32, delivered.is_some()).unwrap();
        let cause = || {
            d.refusal.clone().unwrap_or_else(|| {
                label_text(
                    match t.verdict {
                        Verdict::CommitRefused => 54,
                        Verdict::AppRefused => 55,
                        Verdict::ReplyRefused => 56,
                        _ => unreachable!(),
                    },
                    0,
                    "",
                )
            })
        };
        let commit = match r.tag {
            0 => Commit::Accepted,
            1 => Commit::Refused { cause: cause() },
            2 => Commit::ReplyRefused { cause: cause() },
            3 => Commit::Door {
                verdict: label_text(32 + t.verdict as u32, 0, ""),
            },
            _ => unreachable!(),
        };
        let writes = t
            .writes
            .iter()
            .enumerate()
            .map(|(j, w)| Written {
                path: w.slot.clone(),
                old: d.old.get(j).cloned().flatten(),
                new: w.value.clone(),
                at: w.source.and_then(|s| self.engine.place(s)),
            })
            .collect();
        let issued = t
            .released
            .iter()
            .filter_map(|id| {
                let (_, w) = self.books.held.get(id)?;
                Some(Issued {
                    ticket: *id,
                    method: w.method.clone(),
                    url: w.url.clone(),
                    target: w.target.clone(),
                })
            })
            .collect();
        let mounts = |items: &[MountKey]| items.iter().cloned().map(MountKey::record).collect();
        Recorded {
            turn: t.index,
            checkpoint: self.checkpoint_at(i + 1, c),
            input,
            arrival: t.arrival,
            handler,
            writes,
            issued,
            cancelled: t.cancelled.clone(),
            completed: delivered.filter(|_| r.payload != 0),
            commit,
            url: t.url.clone(),
            revisions: self.revisions.get(i).copied().unwrap_or_default(),
            mounted: self.mounts.get(i).map(|m| mounts(&m.0)).unwrap_or_default(),
            unmounted: self.mounts.get(i).map(|m| mounts(&m.1)).unwrap_or_default(),
        }
    }

    #[allow(unexpected_cfgs)]
    fn input(&self, i: usize, cause: &Cause, d: &Detail) -> (Input, Handler) {
        let (tag, event) = match cause {
            Cause::Open(_) => (0, 0),
            Cause::Event(e) => (
                1,
                match e {
                    Event::Press { .. } => 0,
                    Event::Text { .. } => 1,
                    Event::Back => 2,
                    Event::DismissModal { .. } => 3,
                    Event::Scroll { .. } => 4,
                    Event::Clock { .. } => 5,
                    Event::Observed { .. } => 6,
                    Event::Shown { .. } => 7,
                    #[cfg(exact_native)]
                    Event::Native { .. } => 8,
                    #[cfg(exact_native)]
                    Event::Submit { .. } => 9,
                },
            ),
            Cause::Deliver(_) => (2, 0),
            Cause::Edit(_) => (3, 0),
            Cause::ClockFired(_) => (4, 0),
        };
        let held = match cause {
            Cause::Deliver(t) => self.books.held.get(t),
            _ => None,
        };
        let plan = k::ses_history_input(tag, event, d.handler.is_some(), held.is_some()).unwrap();
        let label = |id| {
            d.target
                .clone()
                .unwrap_or_else(|| label_text(0, id as u64, ""))
        };
        let input = match (plan.tag, cause) {
            (1, Cause::Event(Event::Scroll { node, position, .. })) => Input::Scroll {
                target: label(*node),
                offset: position.map(|p| label_text(12, p.offset.to_bits(), "")),
            },
            (2, Cause::Event(Event::Clock { by_ms })) => Input::Clock {
                by_ms: by_ms.map(|v| label_text(12, v.to_bits(), "")),
            },
            (2, Cause::ClockFired(f)) => Input::Clock {
                by_ms: f.step.map(|s| label_text(12, s.by_ms.to_bits(), "")),
            },
            (3, Cause::Open(url)) => Input::Open { url: url.clone() },
            (4, Cause::Event(Event::Press { node })) => Input::Press {
                target: label(*node),
            },
            (5, Cause::Event(Event::Text { node, text })) => Input::Type {
                target: label(*node),
                text: text.clone(),
            },
            (6, _) => Input::Back,
            (7, Cause::Deliver(t)) => {
                let reply = match self.journal.get(i) {
                    Some(Entry::Deliver(_, Some(Reply::Response { status, .. }))) => {
                        label_text(1, (*status).into(), "")
                    }
                    Some(Entry::Deliver(_, Some(Reply::Failed { kind, message }))) => {
                        label_text(4 + *kind as u32, 0, message)
                    }
                    Some(Entry::Deliver(_, Some(Reply::Called(Ok(_))))) => label_text(2, 0, ""),
                    Some(Entry::Deliver(_, Some(Reply::Called(Err(f))))) => {
                        label_text(9 + f.kind as u32, 0, &f.message)
                    }
                    _ => label_text(3, 0, ""),
                };
                Input::Deliver { ticket: *t, reply }
            }
            (8, Cause::Edit(token)) => Input::Edit {
                token: token.clone(),
            },
            (10, _) => Input::Other {
                kind: label_text(28 + event - 6, 0, ""),
            },
            _ => unreachable!(),
        };
        let handler = match plan.payload {
            0 => {
                let name = d.handler.clone().unwrap();
                Handler::Action {
                    at: self.engine.declared(Declaration::Action, &name),
                    name,
                }
            }
            1 => {
                let target = held.unwrap().1.target.clone();
                Handler::Lands {
                    at: self.declared_target(&target),
                    target,
                }
            }
            2 => Handler::Router,
            3 => Handler::Absent,
            _ => unreachable!(),
        };
        (input, handler)
    }

    fn declared_target(&self, target: &str) -> Option<String> {
        let r = self.engine.declared(Declaration::Resource, target);
        match k::ses_history_declared(r.is_some()).unwrap() {
            0 => r,
            _ => self.engine.declared(Declaration::Slot, target),
        }
    }

    pub(super) fn abandoned_requests(
        &self,
        retained: &Books<E::Capability>,
        n: usize,
        suffix: &[Turn],
        checkpoint: &str,
    ) -> Vec<Abandoned> {
        // Omitted keys are merged in bounded, disjoint ticket intervals.
        // Each retained key participates in at most one such interval.
        let mut keys = self.books.held.keys().copied();
        let mut omitted = Vec::new();
        loop {
            let mut held: Vec<_> = keys.by_ref().take(PAGE).collect();
            let mut rows = vec![k::SesHistoryOrigin::default(); held.len()];
            let mut kept = retained
                .held
                .range(held.first().copied().unwrap_or(0)..=held.last().copied().unwrap_or(0))
                .map(|(&ticket, _)| ticket);
            let mut count;
            loop {
                let window: Vec<_> = kept.by_ref().take(PAGE).collect();
                count = k::ses_history_restore(&held, &window, &[], &[], 0, &[], &mut rows).unwrap()
                    as usize;
                if count == 0 || window.len() < PAGE {
                    break;
                }
                held.clear();
                held.extend(rows[..count].iter().map(|r| r.ticket));
            }
            omitted.extend(rows[..count].iter().map(|r| k::SesHistoryDropped {
                ticket: r.ticket,
                ..Default::default()
            }));
            if rows.len() < PAGE {
                break;
            }
        }
        // Consecutive turns use a monotone boundary in the committed calls.
        // Borrow only the current page. Never flatten release pairs.
        let mut base = 0;
        let mut end = self.between.len().min(PAGE);
        let mut page = self.between_rows(base, end);

        for (j, turn) in suffix.iter().enumerate() {
            let cursor = loop {
                let used = k::ses_history_boundary(&page, page.len() as u32, (n + j) as u64, true)
                    .unwrap() as usize;

                if used < page.len() || end == self.between.len() {
                    break base + used;
                }
                base = end;
                end = (base + PAGE).min(self.between.len());
                page = self.between_rows(base, end);
            };
            for &ticket in &turn.released {
                let mut lo = 0;
                let mut hi = omitted.len().div_ceil(PAGE);
                while lo < hi {
                    let mid = lo + (hi - lo) / 2;
                    let start = mid * PAGE;
                    let stop = (start + PAGE).min(omitted.len());
                    match k::ses_history_release(
                        &mut omitted[start..stop],
                        ticket,
                        j as u64 + 1,
                        cursor as u64,
                    )
                    .unwrap()
                    {
                        -1 => hi = mid,
                        1 => lo = mid + 1,
                        _ => break,
                    }
                }
            }
        }
        omitted
            .iter()
            .map(|row| {
                let ticket = row.ticket;
                let seen = &self.books.held[&ticket].1;
                let at = row.origin;
                let (issued, handler) = match at {
                    0 => (
                        Cited {
                            turn: self.turns(),
                            checkpoint: self.checkpoint(),
                            input: Input::Other {
                                kind: label_text(58, 0, ""),
                            },
                        },
                        Handler::Absent,
                    ),
                    _ => {
                        let j = at as usize - 1;
                        let t = &suffix[j];
                        let (input, handler) = self.input(
                            n + j,
                            &t.cause,
                            &self.engine.detail(t.index).unwrap_or_default(),
                        );
                        let cursor = row.cursor as usize;
                        (
                            Cited {
                                turn: t.index,
                                checkpoint: self.checkpoint_at(n + j + 1, cursor),
                                input,
                            },
                            handler,
                        )
                    }
                };
                let by = Cited {
                    turn: n as u64,
                    checkpoint: checkpoint.into(),
                    input: Input::Other {
                        kind: label_text(57, 0, ""),
                    },
                };
                let settled = Some(Settled {
                    how: How::Cancelled,
                    by,
                    because: label_text(14, seen.capability.generation, ""),
                });
                Abandoned {
                    capability: seen.capability.clone(),
                    why: Requested {
                        ticket,
                        issued,
                        handler,
                        from: self.declared_target(&seen.target),
                        settled,
                    },
                }
            })
            .collect()
    }

    pub(super) fn why(&mut self, subject: &str) -> Result<Why, String> {
        let q = k::ses_why(self.name.as_bytes(), subject.as_bytes()).unwrap();
        let reference = &subject[q.start as usize..];
        let generation = (q.tag == 2).then_some(q.generation);
        let scene = generation.map(|_| self.engine.scene());
        let exact = scene.as_ref().and_then(|s| shown_node(s, subject));
        let current = self
            .books
            .held
            .get(&q.id)
            .is_some_and(|(_, w)| generation.is_none_or(|g| g == w.capability.generation));
        let route = |visible, archive, issued, path| {
            k::ses_history_route(&q, visible, archive, current, issued, path).unwrap()
        };
        let lookup = match route(exact.is_some(), 4, false, false) {
            1 => {
                let all = self.record(&Range::Since(None)).map_err(|r| r.message)?;
                let (node, shown) = exact.unwrap();
                let mut ans = self.node(&all, subject, node, shown);
                if q.foreign == 0 {
                    ans.abandoned_request =
                        self.abandoned_reference(scene.as_ref().unwrap(), q.id, q.generation);
                }
                return Ok(Why::Node(ans));
            }
            2 => {
                let session = &subject[..q.start as usize - 1];
                return Err(message(16, 0, 0, reference, session, &self.name));
            }
            3 => self.abandoned.lookup_why(q.id, generation),
            _ => AbandonedLookup::NotFound,
        };
        let archive = match &lookup {
            AbandonedLookup::Found(_) => 0,
            AbandonedLookup::Expired(_) => 1,
            AbandonedLookup::SpillUnreadable => 2,
            AbandonedLookup::NotFound => 3,
        };
        if route(false, archive, false, false) == 4 {
            let AbandonedLookup::Found(w) = lookup else {
                unreachable!()
            };
            return Ok(Why::Request(*w));
        }
        let all = self.record(&Range::Since(None)).map_err(|r| r.message)?;
        let request = (q.tag == 1).then(|| self.request(&all, q.id)).flatten();
        let state = self.state(&all, subject);
        let path = state.is_ok();
        let mut action = route(false, archive, request.is_some(), path);
        let plain = (action == 10 && scene.is_none()).then(|| self.engine.scene());
        let shown = plain.as_ref().and_then(|s| shown_node(s, subject));
        if shown.is_some() {
            action = route(true, archive, request.is_some(), path)
        }
        match action {
            1 => {
                let (id, m) = shown.unwrap();
                Ok(Why::Node(self.node(&all, subject, id, m)))
            }
            5 => Err(label_text(17, 0, reference)),
            6 => {
                let AbandonedLookup::Expired(e) = lookup else {
                    unreachable!()
                };
                Ok(Why::ProvenanceExpired(e))
            }
            7 => request.ok_or_else(|| label_text(18, q.id, "")),
            8 => {
                let node = q.id as u32;
                self.engine
                    .scene()
                    .iter()
                    .find(|m| m.node == Some(node))
                    .map(|m| Why::Node(self.node(&all, subject, node, m)))
                    .ok_or_else(|| label_text(19, q.id, ""))
            }
            9 => state,
            10 => match self.engine.excluded(subject) {
                Some(e) => self.absent(&all, subject, e),
                None => state,
            },
            _ => unreachable!(),
        }
    }

    fn abandoned_reference(
        &self,
        scene: &[Mounted],
        ticket: u64,
        generation: u64,
    ) -> Option<String> {
        let current = self
            .books
            .held
            .get(&ticket)
            .is_some_and(|(_, w)| w.capability.generation == generation);
        let found = !current && self.abandoned.has_reference(ticket, generation);
        let mut candidate = message(15, ticket, generation, &self.name, "", "");
        loop {
            match k::ses_history_reference(current, found, shown_node(scene, &candidate).is_some())
                .unwrap()
            {
                0 => return None,
                1 => return Some(candidate),
                2 => candidate.insert(self.name.len() + 1, '0'),
                _ => unreachable!(),
            }
        }
    }

    fn node(&mut self, all: &[Recorded], subject: &str, node: u32, shown: &Mounted) -> Noded {
        let key = MountKey::new(
            shown.site,
            shown.use_id,
            shown.keys.clone().unwrap_or_default(),
        );
        let rank = self.mounts.iter().rposition(|(on, ..)| on.contains(&key));
        let turn = rank.and_then(|i| {
            all.iter()
                .find(|r| k::ses_history_mount(r.turn, i as u64, input_tag(&r.input)).unwrap())
        });
        Noded {
            subject: subject.into(),
            node: node.into(),
            declared: self.engine.located(0, shown.site),
            mount: key.record(),
            mounted: turn.map(Cited::of),
            handler: turn.map(|t| t.handler.clone()),
            abandoned_request: None,
        }
    }

    fn absent(
        &mut self,
        all: &[Recorded],
        subject: &str,
        excluded: Vec<exact_core_engine::Exclusion>,
    ) -> Result<Why, String> {
        let declarations = excluded
            .into_iter()
            .map(|e| {
                let reads = e
                    .reads
                    .iter()
                    .filter_map(|s| match self.state(all, s) {
                        Ok(Why::State(s)) => Some(s),
                        _ => None,
                    })
                    .collect();
                let caller = e
                    .caller
                    .map(|(file, r)| exact_session_host::selection::Place {
                        file,
                        start: r.start,
                        end: r.end,
                    });
                Excluded {
                    declared: self.engine.located(0, e.site),
                    use_id: e.use_id,
                    caller,
                    kind: Some(e.kind.into()),
                    at: self.engine.located(2, e.region),
                    now: Some(e.now.into()),
                    reads,
                }
            })
            .collect();
        Ok(Why::Absent(Absent {
            subject: subject.into(),
            declarations,
        }))
    }

    fn state(&self, all: &[Recorded], path: &str) -> Result<Why, String> {
        let declared = self.engine.declared(Declaration::Slot, path);
        let wide = path.len() > TEXT_PAGE
            || all.len() > PAGE
            || all.iter().map(|r| r.writes.len()).sum::<usize>() > PAGE
            || all
                .iter()
                .flat_map(|r| &r.writes)
                .map(|w| w.path.len())
                .sum::<usize>()
                > TEXT_PAGE;
        if wide {
            // Preserve forward order within a turn. A path can span several
            // loans, so a match must hold on every byte segment.
            let mut state = Stated {
                path: path.into(),
                written: None,
                launched: None,
                earlier: vec![],
                declared,
            };
            for r in all.iter().rev() {
                for w in &r.writes {
                    if path.len() != w.path.len() {
                        continue;
                    }
                    let mut offset = 0;
                    let action = loop {
                        let end = (offset + TEXT_PAGE).min(path.len());
                        let code = k::ses_history_write(
                            &path.as_bytes()[offset..end],
                            &w.path.as_bytes()[offset..end],
                            w.old.is_some(),
                            state.written.is_some().into(),
                        )
                        .unwrap();
                        if code == 0 || end == path.len() {
                            break code;
                        }
                        offset = end;
                    };
                    match action {
                        0 => (),
                        1 => state.written = Some((Cited::of(r), w.clone())),
                        2 => {
                            state.launched = Some(label_text(13, r.turn, &w.new));
                            return Ok(Why::State(state));
                        }
                        3 => state.earlier.push(Cited::of(r)),
                        _ => unreachable!(),
                    }
                }
            }
            if state.written.is_none() && state.declared.is_none() {
                return Err(label_text(20, 0, path));
            }
            return Ok(Why::State(state));
        }
        let (mut writes, mut text) = (vec![], vec![]);
        for (rank, r) in all.iter().enumerate() {
            for (index, w) in r.writes.iter().enumerate() {
                writes.push(k::SesHistoryWrite {
                    rank: rank as u32,
                    index: index as u32,
                    first: text.len() as u32,
                    count: w.path.len() as u32,
                    old: w.old.is_some().into(),
                });
                text.extend_from_slice(w.path.as_bytes());
            }
        }
        let mut picks = vec![0; writes.len()];
        let result = k::ses_history_state(
            path.as_bytes(),
            declared.is_some(),
            &writes,
            &text,
            &mut picks,
        )
        .unwrap();
        let mut state = Stated {
            path: path.into(),
            written: None,
            launched: None,
            earlier: vec![],
            declared,
        };
        match result.tag {
            0 => (),
            1 | 2 => {
                let picked = &writes[picks[0] as usize];
                let t = &all[picked.rank as usize];
                let w = &t.writes[picked.index as usize];
                if result.tag == 1 {
                    state.written = Some((Cited::of(t), w.clone()));
                } else {
                    state.launched = Some(label_text(13, t.turn, &w.new));
                }
                state.earlier = picks[1..result.payload as usize]
                    .iter()
                    .map(|&i| Cited::of(&all[writes[i as usize].rank as usize]))
                    .collect();
            }
            3 => return Err(label_text(20, 0, path)),
            _ => unreachable!(),
        }
        Ok(Why::State(state))
    }

    fn request(&self, all: &[Recorded], ticket: u64) -> Option<Why> {
        let wide = all.len() > PAGE
            || all
                .iter()
                .map(|r| 2 + r.issued.len() + r.cancelled.len())
                .sum::<usize>()
                > PAGE
            || all
                .iter()
                .map(|r| r.url.len() + r.issued.iter().map(|v| v.target.len()).sum::<usize>())
                .sum::<usize>()
                > TEXT_PAGE;
        let mut q = k::SesHistoryQuery::default();
        let bytes;
        let (first, target) = if wide {
            let same = |a: &str, b: &str| {
                a.len() == b.len()
                    && a.as_bytes()
                        .chunks(TEXT_PAGE)
                        .zip(b.as_bytes().chunks(TEXT_PAGE))
                        .all(|(a, b)| k::ses_history_shown(true, true, a, b).unwrap())
            };
            for (i, r) in all.iter().enumerate() {
                let rank = i as u64 + 1;
                for (j, x) in r.issued.iter().enumerate() {
                    let equal = q.issue != 0
                        && same(
                            &all[q.issue as usize - 1].issued[q.item as usize - 1].target,
                            &x.target,
                        );
                    k::ses_history_event(&mut q, ticket, rank, j as u64 + 1, 1, x.ticket, equal)
                        .unwrap();
                }
                for &id in &r.cancelled {
                    k::ses_history_event(&mut q, ticket, rank, 0, 2, id, false).unwrap();
                }
                if let Input::Deliver { ticket: id, .. } = r.input {
                    k::ses_history_event(&mut q, ticket, rank, 0, 3, id, false).unwrap();
                }
                if k::ses_history_event(
                    &mut q,
                    ticket,
                    rank,
                    0,
                    0,
                    commit_tag(&r.commit),
                    i > 0 && same(&all[i - 1].url, &r.url),
                )
                .unwrap()
                {
                    break;
                }
            }
            let first = &all[q.issue.checked_sub(1)? as usize];
            (first, first.issued[q.item as usize - 1].target.as_str())
        } else {
            let mut facts = vec![];
            let mut pool = vec![];
            for (i, r) in all.iter().enumerate() {
                let mut push = |tag, id, text: &str| {
                    facts.push(k::SesHistoryFact {
                        tag,
                        rank: i as u32,
                        id,
                        first: pool.len() as u32,
                        count: text.len() as u32,
                    });
                    pool.extend_from_slice(text.as_bytes());
                };
                push(0, commit_tag(&r.commit), &r.url);
                for w in &r.issued {
                    push(1, w.ticket, &w.target)
                }
                for &t in &r.cancelled {
                    push(2, t, "")
                }
                if let Input::Deliver { ticket, .. } = r.input {
                    push(3, ticket, "")
                }
            }
            bytes = pool;
            let d = k::ses_history_request(ticket, &facts, &bytes).unwrap();
            let origin = facts.get(d.issue.checked_sub(1)? as usize)?;
            let target = std::str::from_utf8(
                &bytes[origin.first as usize..(origin.first + origin.count) as usize],
            )
            .unwrap();
            q.settled = d.settled as u64;
            q.reason = d.reason;
            q.next = d.next;
            (&all[origin.rank as usize], target)
        };
        let d = q;
        let settled = d.settled.checked_sub(1).map(|i| {
            let r = &all[i as usize];
            let (how, because) = match d.reason {
                1..=4 => (
                    How::Cancelled,
                    message(
                        20 + d.reason,
                        d.next,
                        0,
                        &all[i as usize - 1].url,
                        &r.url,
                        "",
                    ),
                ),
                5 => {
                    let Commit::Door { verdict } = &r.commit else {
                        unreachable!()
                    };
                    (How::RefusedAtDoor, verdict.clone())
                }
                6 => (
                    How::Completed,
                    match &r.commit {
                        Commit::Accepted => label_text(25, 0, ""),
                        Commit::Refused { cause } => label_text(26, 0, cause),
                        Commit::ReplyRefused { cause } => label_text(27, 0, cause),
                        _ => unreachable!(),
                    },
                ),
                _ => unreachable!(),
            };
            Settled {
                how,
                because,
                by: Cited::of(r),
            }
        });
        Some(Why::Request(Requested {
            ticket,
            issued: Cited::of(first),
            handler: first.handler.clone(),
            from: self.declared_target(target),
            settled,
        }))
    }
}

pub(super) fn shown_node<'a>(scene: &'a [Mounted], test_id: &str) -> Option<(u32, &'a Mounted)> {
    scene.iter().find_map(|m| {
        let id = m.test_id.as_deref();
        k::ses_history_shown(
            m.node.is_some(),
            id.is_some(),
            id.unwrap_or_default().as_bytes(),
            test_id.as_bytes(),
        )
        .unwrap()
        .then(|| (m.node.unwrap(), m))
    })
}

fn input_tag(i: &Input) -> u32 {
    match i {
        Input::Studio(_) => 0,
        Input::Scroll { .. } => 1,
        Input::Clock { .. } => 2,
        Input::Open { .. } => 3,
        Input::Press { .. } => 4,
        Input::Type { .. } => 5,
        Input::Back => 6,
        Input::Deliver { .. } => 7,
        Input::Edit { .. } => 8,
        Input::Style { .. } => 9,
        Input::Other { .. } => 10,
    }
}

fn commit_tag(c: &Commit) -> u64 {
    match c {
        Commit::Accepted => 0,
        Commit::Refused { .. } => 1,
        Commit::ReplyRefused { .. } => 2,
        Commit::Door { .. } => 3,
    }
}
