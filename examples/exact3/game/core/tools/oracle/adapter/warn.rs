use crate::tools_k::ffi;

#[derive(Default)]
pub(crate) struct Sites {
    bytes: Vec<u8>,
    locations: Vec<(At, &'static str)>,
}

fn note(
    s: &mut Sites,
    kind: WarningKind,
    at: At,
    name: &'static str,
    detail: &[u8],
    a: u64,
    b: u64,
    seen: bool,
    read: ffi::GcToolsRead,
) {
    let old = s.bytes.len();
    let mut location = vec![0; 128];
    let mut payload = vec![0; 128];
    let grow = |v: &mut Vec<u8>| {
        let n = v.len().saturating_mul(2).clamp(256, u32::MAX as usize);
        assert!(n > v.len());
        v.resize(n, 0);
    };
    loop {
        let r = ffi::gc_tools_issue(
            kind as u32,
            at.file().as_bytes(),
            at.line(),
            at.column(),
            name.as_bytes(),
            detail,
            a,
            b,
            seen,
            &read,
            old.try_into().unwrap(),
            &mut s.bytes,
            &mut location,
            &mut payload,
        )
        .unwrap();
        match r.status {
            0 => {
                s.bytes.truncate(r.used as _);
                if r.added != 0 {
                    s.locations.push((at, name));
                }
                return;
            }
            1 => {
                grow(&mut location);
                grow(&mut payload);
            }
            2 => grow(&mut s.bytes),
            3 => {
                s.bytes.truncate(old);
                panic!("attempt to subtract with overflow");
            }
            4 => {
                s.bytes.truncate(old);
                panic!("attempt to add with overflow");
            }
            _ => unreachable!(),
        }
    }
}

impl Sim {
    pub fn warnings(&self) -> Vec<Warning> {
        let sites = &self.tools.warnings;
        let mut pos = 0;
        sites
            .locations
            .iter()
            .map(|&(at, name)| {
                let row = ffi::gc_sim_warnings(&sites.bytes, pos).unwrap();
                let kind = [
                    WarningKind::Tie,
                    WarningKind::ResourceWhole,
                    WarningKind::HeldOnly,
                    WarningKind::PresentOutside,
                ][row.kind as usize];
                pos = row.end;
                let text =
                    String::from_utf8(sites.bytes[row.text as usize..row.end as usize].to_vec())
                        .unwrap();
                Warning {
                    kind,
                    at,
                    name,
                    count: row.count,
                    text,
                }
            })
            .collect()
    }
}

pub(crate) fn gather(sim: &mut Sim) {
    let word = |e: crate::Entity| u64::from(e.index) | (u64::from(e.generation) << 32);
    for (at, winner, other, key) in sim.world.store.work().ties() {
        note(
            &mut sim.tools.warnings,
            WarningKind::Tie,
            at,
            "",
            key.as_bytes(),
            word(winner),
            word(other),
            false,
            Default::default(),
        );
    }
}

pub(crate) fn after_tick(sim: &mut Sim, tick: Tick) {
    let world = &sim.world;
    let tools = &mut sim.tools;
    tools.streaks.resize(world.schema.resources.len(), 0);
    let writes: Vec<_> = (0..tools.streaks.len())
        .map(|slot| ffi::GcToolsWrite {
            written: world.resources.marked(slot, tools.began).into(),
            located: world.resources.written_at(slot).is_some().into(),
            paged: world.resources.is_paged(slot).into(),
        })
        .collect();
    let mut start = 0;
    loop {
        let next = ffi::gc_tools_next_write(&writes, start, &mut tools.streaks).unwrap();
        if next == u32::MAX {
            break;
        }
        let slot = next as usize;
        tools.resource_bytes.clear();
        world.resources.encode(slot, &mut tools.resource_bytes);
        let bytes = tools.resource_bytes.as_bytes().len() as u64;
        note(
            &mut tools.warnings,
            WarningKind::ResourceWhole,
            world.resources.written_at(slot).unwrap(),
            world.schema.resources[slot].name,
            &[],
            tick.0,
            bytes,
            false,
            Default::default(),
        );
        start = next + 1;
    }
    for (player, action, at) in sim.input.held_only() {
        note(
            &mut tools.warnings,
            WarningKind::HeldOnly,
            at,
            "",
            action.as_bytes(),
            tick.0,
            player.0.into(),
            false,
            Default::default(),
        );
    }
}

pub(crate) fn after_present(sim: &mut Sim, report: &crate::PresentReport) {
    use crate::read::Dependency::*;
    let tick = sim.world.tick();
    if let Some((name, read)) = report.outside_read {
        let last = sim.scopes.outside_tick;
        let (kind, first, second) = match read {
            Row(c, i) => (0, c as u64, i.into()),
            Column(c) => (1, c as u64, 0),
            Resource(c) => (2, c as u64, 0),
            #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
            Look(a, b) => (3, a, b),
            Life(i) => (4, i.into(), 0),
            Lives => (5, 0, 0),
            Epoch(i) => (6, i.into(), 0),
            Tick => (7, 0, 0),
            Revision => (8, 0, 0),
            Reset => (9, 0, 0),
            Before((a, b)) => (10, a.into(), b.into()),
        };
        note(
            &mut sim.tools.warnings,
            WarningKind::PresentOutside,
            std::panic::Location::caller(),
            name,
            &[],
            tick.0,
            last.map_or(0, |t| t.0),
            last.is_some(),
            ffi::GcToolsRead {
                kind,
                first,
                second,
            },
        );
        sim.scopes.outside_tick = Some(tick);
    }
}
