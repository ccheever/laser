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
    while let Some((tag, i, y, z, _, _, _)) = batch.next() {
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
            parent: y.checked_sub(1),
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
fn validate<'a>(plan: &Plan, raw: &'a [Route<'a>]) -> Checked<'a> {
    let bytes = project(&location_input(plan), 3, raw.len());
    let mut batch = rows(&bytes).peekable();
    let mut domains = Vec::new();
    while let Some((tag, _, id, _, _, _, _)) = batch.next() {
        assert_eq!(tag, 1);
        let items =
            std::iter::from_fn(|| batch.next_if(|r| r.0 == 9).map(|r| r.4.into())).collect();
        domains.push((raw[id].name, StaticPages::new(items)));
    }
    #[cfg(test)]
    {
        let c = &plan.facts.publication_work.location_checks;
        c.set(c.get() + 1);
    }
    #[cfg(all(test, debug_assertions))]
    if plan.facts.publication_work.routing.is_some() {
        let t = Routes::observed_with_static_pages(raw, domains).map_err(|e| e.to_string())?;
        let c = &plan.facts.publication_work.location_validation_visits;
        c.set(c.get() + t.path_visits().0);
        return Ok(t);
    }
    let table = Routes::with_static_pages(raw, domains).map_err(|e| e.to_string())?;
    #[cfg(all(test, debug_assertions))]
    {
        let c = &plan.facts.publication_work.location_validation_visits;
        c.set(c.get() + table.path_visits().0);
    }
    Ok(table)
}

pub(crate) struct CheckedLocations<'a> {
    rows: &'a [Route<'a>],
    state: std::cell::Cell<u32>,
    payload: std::cell::RefCell<Option<Checked<'a>>>,
}
impl<'a> CheckedLocations<'a> {
    pub(crate) fn new(rows: &'a [Route<'a>]) -> Self {
        Self {
            rows,
            state: Default::default(),
            payload: Default::default(),
        }
    }
}
pub(crate) trait LocationLookup {
    fn checked(&self, plan: &Plan) -> Checked<'_>;
}
impl LocationLookup for CheckedLocations<'_> {
    fn checked(&self, plan: &Plan) -> Checked<'_> {
        #[cfg(test)]
        let bypass = plan.facts.publication_work.rebuild_location_table as u32;
        #[cfg(not(test))]
        let bypass = 0;
        let mut state = [self.state.get()];
        match k::web_routespec_lookup(&mut state, bypass, 0).unwrap() {
            0 => {
                let reply = validate(plan, self.rows);
                let result = 1 + reply.is_err() as u32;
                assert_eq!(
                    k::web_routespec_lookup(&mut state, bypass, result).unwrap(),
                    result as i64
                );
                if self.state.get() != state[0] {
                    self.payload.replace(Some(reply.clone()));
                    self.state.set(state[0]);
                }
                reply
            }
            1 | 2 => self.payload.borrow().clone().unwrap(),
            _ => unreachable!(),
        }
    }
}

pub(super) fn location_table<T>(
    plan: &Plan,
    use_table: impl FnOnce(&Routes<'_>) -> Result<T, String>,
) -> Result<T, String> {
    let params;
    let projected;
    let table = match plan.locations {
        Some(lookup) => lookup.checked(plan)?,
        None => {
            params = location_params(plan);
            projected = location_rows(plan, &params);
            validate(plan, &projected)?
        }
    };
    #[cfg(all(test, debug_assertions))]
    let before = table.path_visits().1;
    let answer = use_table(&table);
    #[cfg(all(test, debug_assertions))]
    {
        let c = &plan.facts.publication_work.location_lookup_visits;
        c.set(c.get() + table.path_visits().1 - before);
    }
    answer
}
