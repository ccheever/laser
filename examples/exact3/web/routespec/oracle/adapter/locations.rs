use crate::plan::Plan;
use exact_location::{Declared, Param, Place, Route, Routes, StaticPages};

fn project(p: &Packet, mode: u32, limit: usize) -> Vec<u8> {
    output(|dst| k::web_routespec_locations(&p.0, mode, limit as u32, dst))
}

fn borrowed<'a>(plan: &'a Plan, p: &Packet, mode: u32) -> Vec<&'a str> {
    // Resolve the K spans against the borrowed strings in the same packet.
    let mut source = std::collections::BTreeMap::new();
    let mut offset = 0;
    let mut queries = plan.query_params.iter();
    for (tag, id, _, _, a, b, c) in rows(&p.0) {
        if tag == 1 {
            source.insert(offset + 28 + a.len(), plan.str(plan.routes[id].pattern));
        }
        if tag == 4 {
            source.insert(offset + 28, plan.str(queries.next().unwrap().name));
        }
        offset += 28 + a.len() + b.len() + c.len();
    }
    spans(&p.0, mode)
        .into_iter()
        .map(|r| {
            let (&start, &s) = source.range(..=r.start).next_back().unwrap();
            &s[r.start - start..r.end - start]
        })
        .collect()
}

pub(super) fn declared_rows<'a>(plan: &'a Plan) -> (Vec<Declared<'a>>, Vec<&'a str>, Vec<&'a str>) {
    let p = location_input(plan);
    let bytes = project(&p, 0, u32::MAX as usize);
    let mut result = Vec::new();
    let mut batch = rows(&bytes).peekable();
    while let Some((tag, i, y, z, _, _, marker)) = batch.next() {
        assert_eq!(tag, 1);
        let r = &plan.routes[i];
        let pages = (z & 16 != 0).then(|| {
            StaticPages::new(
                std::iter::from_fn(|| batch.next_if(|r| r.0 == 9).map(|r| r.4.into())).collect(),
            )
        });
        result.push(Declared {
            name: plan.str(r.name),
            pattern: plan.str(r.pattern),
            parent: if marker.is_empty() {
                y.checked_sub(1)
            } else {
                Some(u32::MAX as usize)
            },
            tab: z & 1 != 0,
            notfound: z & 2 != 0,
            pages,
        });
    }
    (result, borrowed(plan, &p, 2), borrowed(plan, &p, 3))
}

pub(crate) fn location_params(plan: &exact_plan::Plan) -> Vec<Vec<Param<'_>>> {
    let bytes = project(&location_input(plan), 1, u32::MAX as usize);
    let mut result = vec![];
    for (tag, i, y, z, a, _, _) in rows(&bytes) {
        let name = match tag {
            1 => {
                result.push(Vec::new());
                continue;
            }
            2 => &plan.str(plan.routes[i].pattern)[y..y + a.len()],
            3 => plan.str(plan.query_params[y].name),
            _ => unreachable!(),
        };
        result[i].push(Param {
            name,
            kind: exact_location::Kind::Text,
            required: z != 0,
        });
    }
    result
}

pub(crate) fn location_rows<'a>(
    plan: &'a exact_plan::Plan,
    params: &'a [Vec<Param<'a>>],
) -> Vec<Route<'a>> {
    let bytes = project(&location_input(plan), 2, params.len());
    rows(&bytes)
        .map(|(_, i, y, z, _, _, _)| {
            let r = &plan.routes[i];
            Route {
                name: plan.str(r.name),
                pattern: plan.str(r.pattern),
                params: &params[i],
                places: match z {
                    0 => &[Place::Main],
                    1 => &[Place::Main, Place::Context],
                    _ => unreachable!(),
                },
                contexts: &[],
                default_context: None,
                outlets: &[],
                parent: y.checked_sub(1).map(|j| plan.str(plan.routes[j].name)),
                presentation: exact_location::Presentation::Column,
            }
        })
        .collect()
}

type Checked<'a> = Result<Routes<'a>, String>;
fn validate<'a>(plan: &Plan, raw: &'a [Route<'a>], request: i64) -> Checked<'a> {
    let bytes = project(&location_input(plan), 3, raw.len());
    let mut batch = rows(&bytes).peekable();
    let mut domains = Vec::new();
    while let Some((tag, _, id, _, _, _, _)) = batch.next() {
        assert_eq!(tag, 1);
        let items =
            std::iter::from_fn(|| batch.next_if(|r| r.0 == 9).map(|r| r.4.into())).collect();
        domains.push((raw[id].name, StaticPages::new(items)));
    }
    match request {
        3 => Routes::with_static_pages(raw, domains),
        #[cfg(all(test, debug_assertions))]
        4 => Routes::observed_with_static_pages(raw, domains),
        _ => unreachable!(),
    }
    .map_err(|e| e.to_string())
}

#[derive(Default)]
struct Storage<'a> {
    state: [u32; 3],
    tables: [Option<Routes<'a>>; 1],
    error: Vec<u8>,
}
pub(crate) struct CheckedLocations<'a> {
    rows: &'a [Route<'a>],
    storage: std::cell::RefCell<Storage<'a>>,
}
impl<'a> CheckedLocations<'a> {
    pub(crate) fn new(rows: &'a [Route<'a>]) -> Self {
        Self {
            rows,
            storage: Default::default(),
        }
    }
}
pub(crate) trait LocationLookup {
    fn checked(&self, plan: &Plan) -> Checked<'_>;
}

fn visits(_table: &Routes<'_>) -> (u64, u64) {
    #[cfg(all(test, debug_assertions))]
    {
        let (validation, lookup) = _table.path_visits();
        (validation as u64, lookup as u64)
    }
    #[cfg(not(all(test, debug_assertions)))]
    (0, 0)
}

impl LocationLookup for CheckedLocations<'_> {
    fn checked(&self, plan: &Plan) -> Checked<'_> {
        #[cfg(test)]
        let work = &plan.facts.publication_work;
        #[cfg(test)]
        let (bypass, mut counts) = (
            work.rebuild_location_table as u32,
            [
                work.location_checks.get() as u64,
                work.location_validation_visits.get() as u64,
            ],
        );
        #[cfg(not(test))]
        let (bypass, mut counts) = (0, [0; 2]);
        #[cfg(all(test, debug_assertions))]
        let observe = work.routing.is_some() as u32;
        #[cfg(not(all(test, debug_assertions)))]
        let observe = 0;
        let Storage {
            state,
            tables,
            error,
        } = &mut *self.storage.borrow_mut();
        let request =
            k::web_routespec_checked(state, &mut counts, bypass, observe, 0, 0, &[], error)
                .unwrap();
        #[cfg(test)]
        work.location_checks.set(counts[0] as usize);
        match request {
            1 => return Ok(tables[state[1] as usize - 1].as_ref().unwrap().clone()),
            2 => return Err(String::from_utf8(error[..state[1] as usize].to_vec()).unwrap()),
            3 | 4 => (),
            _ => panic!("bad location request {request}"),
        }
        let reply = validate(plan, self.rows, request);
        let (completion, cost, message) = match &reply {
            Ok(t) => (1, visits(t).0, &[][..]),
            Err(e) => (2, 0, e.as_bytes()),
        };
        let action = loop {
            let code = k::web_routespec_checked(
                state,
                &mut counts,
                bypass,
                observe,
                completion,
                cost,
                message,
                error,
            )
            .unwrap();
            if code != -1 {
                break code;
            }
            assert!(error.len() < message.len());
            error.resize(message.len(), 0);
        };
        #[cfg(test)]
        work.location_validation_visits.set(counts[1] as usize);
        match action {
            5 => tables[state[1] as usize - 1] = Some(reply.as_ref().unwrap().clone()),
            6 | 7 => (),
            _ => panic!("bad location completion {action}"),
        }
        reply
    }
}

pub(super) fn location_table<T>(
    plan: &Plan,
    use_table: impl FnOnce(&Routes<'_>) -> Result<T, String>,
) -> Result<T, String> {
    let (params, rows, local);
    let supplied = plan.locations.is_some() as u32;
    let mut state = [0; 3];
    let acquired = match k::web_routespec_table(&mut state, supplied, 0, 0).unwrap() {
        1 => plan.locations.unwrap().checked(plan),
        2 => {
            params = location_params(plan);
            rows = location_rows(plan, &params);
            local = CheckedLocations::new(&rows);
            local.checked(plan)
        }
        code => panic!("bad table request {code}"),
    };
    let (event, before) = match &acquired {
        Ok(t) => (1, visits(t).1),
        Err(_) => (2, 0),
    };
    match k::web_routespec_table(&mut state, supplied, event, before).unwrap() {
        3 => (),
        4 => return Err(acquired.err().unwrap()),
        code => panic!("bad table acquisition {code}"),
    }
    let table = acquired.unwrap();
    let answer = use_table(&table);
    #[cfg(all(test, debug_assertions))]
    let counter = &plan.facts.publication_work.location_lookup_visits;
    #[cfg(all(test, debug_assertions))]
    {
        state[2] = counter.get() as u64;
    }
    let event = 3 + answer.is_err() as u32;
    let action = k::web_routespec_table(&mut state, supplied, event, visits(&table).1).unwrap();
    #[cfg(all(test, debug_assertions))]
    counter.set(state[2] as usize);
    match action {
        4 => Err(answer.err().unwrap()),
        5 => Ok(answer.unwrap()),
        code => panic!("bad table completion {code}"),
    }
}
