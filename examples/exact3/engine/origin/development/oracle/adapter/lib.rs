// Typed dependency ports for the development requests. All loans are synchronous.
use contract::CompiledCollection as App;
use exact_core_engine::{Compiled, CoreEngine};
use exact_engine_api::{Node, Viewport};
use exact_engine_origin::{
    development_plan, notebook_write_stamps, Collecting, CollectionLinks, Origin,
    SelectedCollection,
};
use exact_plan::{
    collection::{Admission, CollectionPlan},
    Plan,
};
use exact_style::StyleRead;
use exact_style_api::StyleTrace;

#[allow(unused_imports)]
mod bindings {
    include!(concat!(env!("EOD_ABI"), "/development.rs"));
}
use bindings::ffi as k;
include!(concat!(env!("EOD_ABI"), "/requests.rs"));

pub trait Development: Sized {
    fn compiled(app: &App, session: u64, origin: Origin) -> Result<Self, String>;
    fn compiled_selected(
        app: &App,
        session: u64,
        origin: Origin,
        selection: SelectedCollection,
    ) -> Result<Self, String>;
    fn style_trace(&mut self, node: Node, property: &str) -> Result<StyleTrace, String>;
}

impl Development for Collecting {
    fn compiled(app: &App, session: u64, origin: Origin) -> Result<Self, String> {
        open(k::eod_compiled().unwrap(), app, session, origin, None)
    }

    fn compiled_selected(
        app: &App,
        session: u64,
        origin: Origin,
        selection: SelectedCollection,
    ) -> Result<Self, String> {
        open(
            k::eod_compiled_selected().unwrap(),
            app,
            session,
            origin,
            Some(selection),
        )
    }

    fn style_trace(&mut self, node: Node, property: &str) -> Result<StyleTrace, String> {
        trace(k::eod_style_trace().unwrap(), self, node, property)
    }
}

pub fn compiled_with_application(
    app: &App,
    session: u64,
    origin: Origin,
    selection: SelectedCollection,
    authored: bool,
) -> Result<Collecting, String> {
    open(
        k::eod_compiled_with_application(authored).unwrap(),
        app,
        session,
        origin,
        Some(selection),
    )
}

pub fn application_style_trace(
    engine: &mut Collecting,
    node: Node,
    property: &str,
) -> Result<StyleTrace, String> {
    trace(
        k::eod_application_style_trace().unwrap(),
        engine,
        node,
        property,
    )
}

fn complete<T>(tag: u32, answer: Result<T, String>) -> Result<T, String> {
    match (tag, answer) {
        (EOD_REFUSED, Err(e)) => Err(e),
        (EOD_REFUSED, Ok(_)) | (_, Err(_)) => panic!("inconsistent K completion {tag}"),
        (_, Ok(value)) => Ok(value),
    }
}

fn finish<T>(tag: u32, answer: Result<T, String>) -> Result<T, String> {
    assert!(matches!(tag, EOD_DONE | EOD_REFUSED));
    complete(tag, answer)
}

// Bind the origin ABI mask to its private typed decoder and window callbacks.
fn bind_links(bits: u32) -> CollectionLinks {
    if bits == 40 {
        return CollectionLinks::NOTEBOOK;
    }
    let mut links = CollectionLinks::FLAT;
    // with_paging captures the decoder at the instant it is installed.
    if bits & 16 != 0 && bits & 64 == 0 {
        links = links.with_paging();
    }
    if bits & 1 != 0 {
        links = links.with_mapped_fields();
    }
    if bits & 2 != 0 {
        links = links.with_composite_window();
    }
    if bits & 4 != 0 {
        links = links.with_served_order();
    }
    if bits & 8 != 0 {
        links = links.with_projected_order();
    }
    if bits & 64 != 0 {
        links = links.with_paging();
    }
    links
}

fn open(
    mut tag: u32,
    app: &App,
    session: u64,
    origin: Origin,
    mut selection: Option<SelectedCollection>,
) -> Result<Collecting, String> {
    let mut admitted = None;
    let mut links = None;
    let mut directory = None;
    loop {
        let next = |ok| k::eod_open_next(tag, ok, false).unwrap();
        match tag {
            EOD_ADMIT_OPEN => {
                let answer =
                    development_plan(&app.envelope, Admission::Open).map_err(|e| e.to_string());
                tag = next(answer.is_ok());
                admitted = Some(complete(tag, answer)?);
            }
            EOD_LINKS => {
                let plan = admitted.as_ref().unwrap();
                let d = plan.declaration();
                let flags = [
                    d.has_mapped_fields(),
                    d.has_composite_key(),
                    d.is_in_served_order(),
                    d.has_projected_order(),
                    plan.paging().is_some(),
                    notebook_write_stamps(plan),
                    d.served.is_some(),
                ];
                let facts: u32 = flags
                    .iter()
                    .enumerate()
                    .map(|(i, &b)| u32::from(b) << i)
                    .sum();
                links = Some((facts, k::eo_for_admitted_plan(facts).unwrap()));
                tag = next(true);
            }
            EOD_SELECT => {
                let (facts, mask) = links.take().unwrap();
                let accepted = k::eo_select(facts, mask).unwrap();
                // Origin must construct the opaque selection or supply its typed refusal.
                let answer = bind_links(mask).select(admitted.take().unwrap());
                assert_eq!(accepted, answer.is_ok(), "selection disagrees with origin");
                tag = next(accepted);
                selection = Some(complete(tag, answer)?);
            }
            EOD_DIRECTORY | EOD_TEST_DIRECTORY => {
                directory = Some(app.directory.clone());
                tag = next(true);
            }
            EOD_OPEN | EOD_TEST_OPEN => {
                let mut words = [0; 3];
                assert!(k::eod_viewport(&mut words).unwrap());
                let [width, height, font] = words.map(f32::from_bits);
                let inner = |plan: Plan, opened: &CollectionPlan| {
                    let map = k::eod_inner(tag).unwrap();
                    assert!(matches!(map, EOD_MAP | EOD_TEST_MAP));
                    let mapped = Compiled::mapped(plan, &app.map, directory.unwrap());
                    let ctor = k::eod_open_next(
                        map,
                        mapped.is_ok(),
                        mapped.is_ok() && opened.needs_account_classification(),
                    )
                    .unwrap();
                    let compiled = complete(ctor, mapped)?;
                    let result = match ctor {
                        EOD_ORDINARY => CoreEngine::compiled(&compiled, session),
                        EOD_ACCOUNTS => CoreEngine::compiled_with_accounts(&compiled, session),
                        EOD_TEST => CoreEngine::compiled_for_test(&compiled, session, false),
                        EOD_TEST_ACCOUNTS => {
                            CoreEngine::compiled_for_test(&compiled, session, true)
                        }
                        _ => unreachable!(),
                    };
                    finish(
                        k::eod_open_next(ctor, result.is_ok(), false).unwrap(),
                        result,
                    )
                };
                let answer = Collecting::opened_selected(
                    selection.unwrap(),
                    session,
                    Viewport {
                        width,
                        height,
                        font,
                    },
                    origin,
                    inner,
                );
                return finish(next(answer.is_ok()), answer);
            }
            _ => unreachable!(),
        }
    }
}

fn text(tag: u32) -> String {
    let mut bytes = [0; 64];
    let len = k::eod_text(tag, &mut bytes).unwrap() as usize;
    assert!(len > 0);
    std::str::from_utf8(&bytes[..len]).unwrap().to_owned()
}

include!("compare.rs");

fn trace(
    start: u32,
    engine: &mut Collecting,
    node: Node,
    property: &str,
) -> Result<StyleTrace, String> {
    assert_eq!(start, EOD_READ);
    let step = |tag, ok| k::eod_trace_next(tag, ok).unwrap();
    let mut tag = start;
    let table = engine.engine().read_development(|plan, dir| {
        tag = step(tag, true);
        let mut app: Option<App> = None;
        let mut again: Option<Plan> = None;
        loop {
            match tag {
                EOD_COMPILE => {
                    let result = contract::compile_path_collection_mapped(&dir.join(text(tag)))
                        .map_err(|e| e.to_string());
                    tag = step(tag, result.is_ok());
                    app = Some(complete(tag, result)?);
                }
                EOD_RUNNING => {
                    let result = Collecting::running_plan(&app.as_ref().unwrap().envelope);
                    tag = step(tag, result.is_ok());
                    again = Some(complete(tag, result)?);
                }
                EOD_COMPARE => tag = compare(&plan.encode(), &again.take().unwrap().encode()),
                EOD_CHANGED => return Err(text(tag)),
                EOD_TABLE => return app.unwrap().map.selection_table(&plan.encode(), dir),
                _ => unreachable!(),
            }
        }
    });
    let tag = step(tag, table.is_ok());
    let table = complete(tag, table)?;
    assert_eq!(tag, EOD_TRACE);
    let result = engine.style_traced(StyleRead::style_trace_from, (node, property, &table));
    finish(step(tag, result.is_ok()), result)
}
