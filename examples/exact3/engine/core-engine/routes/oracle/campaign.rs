#![allow(dead_code)]
mod binding {
    include!("abi/routes.rs");
}
mod routes_k {
    pub mod route {
        include!("abi/route.rs");
    }
}
mod wire {
    use crate::routes_k;
    // TRANSPORT
}
use binding as k;
use exact_core::layout_seam::ViewportFold;
use exact_route::*;
struct Constraints {
    width: i32,
}
// GEOMETRY

fn draw(s: &mut u64) -> u32 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    (*s >> 14) as u32
}
fn geometry(s: &mut u64) -> usize {
    let edge = [
        0, 0x80000000, 0x7f800000, 0xff800000, 0x7fc00000, 1, 0x3f000000, 0x43f00000, 0x43f08000,
    ];
    let mut cases = 0;
    for i in 0..1_000_000 {
        let mut v = [0; 6];
        for (j, p) in v.iter_mut().enumerate() {
            *p = if i < edge.len() * 6 && j == i % 6 {
                edge[i / 6]
            } else if i < edge.len() * 6 {
                [100f32, 5., 0., 100., 105., 120.][j].to_bits()
            } else {
                draw(s)
            };
        }
        let mut f = ViewportFold::default();
        f.cols = if i % 17 == 16 && i >= 54 { 1 } else { 2 };
        f.rows = 1;
        f.separating = i < 54 || i % 11 != 0;
        f.hinge_x = f32::from_bits(v[0]);
        f.hinge_w = f32::from_bits(v[1]);
        f.segment_count = if (i < 54 && i % 6 < 2) || (i >= 54 && i % 2 == 0) {
            0
        } else {
            2
        };
        f.segments[0].x = f32::from_bits(v[2]);
        f.segments[0].width = f32::from_bits(v[3]);
        f.segments[1].x = f32::from_bits(v[4]);
        f.segments[1].width = f32::from_bits(v[5]);
        let width = if i < 54 { 640 * 64 } else { draw(s) as i32 };
        let want = viewport_geometry_from_fold(Constraints { width }, &f);
        let mut dst = [0; 4];
        let split = &v[..if f.segment_count == 0 { 2 } else { 6 }];
        assert_eq!(
            k::ce_routes_geometry(width, f.cols as u32, f.separating, split, &mut dst).unwrap(),
            0
        );
        let (x, w) = want.hinge.map(|h| (h.x_px, h.width_px)).unwrap_or_default();
        assert_eq!(
            dst,
            [want.width_px, want.dual_screen as u32, x, w],
            "geometry {i} {width} {v:?}"
        );
        cases += 1;
    }
    cases
}
fn row(name: &str, pattern: &str, parent: Option<usize>, tab: bool) -> Route {
    Route {
        name: name.into(),
        pattern: pattern.into(),
        parent,
        tab,
        notfound: false,
        allowed_values: None,
    }
}
fn main() {
    let end = u32::MAX as usize;
    assert_eq!(route_grow(end/2), Some(end-1));
    assert_eq!(route_grow(end/2+1), Some(end));
    assert_eq!(route_grow(end-1), Some(end));
    assert_eq!(route_grow(end), None);
    for code in 0..=11 {
        for (left,right) in [("", ""), ("café", ""), ("", "東"), ("a\0é", "∑b")] {
            for width in 1..=5 {
                assert_eq!(route_chunks(code,left,right,width),route_render(code,left,right));
            }
        }
    }
    let long="🞄".repeat(300_000);
    assert_eq!(route_render(0,&long,"東"),format!("{long}#東"));
    use exact_location::Reason::{
        Duplicate, Escape, Limit, Missing, Placement, Syntax, Type, UnknownParameter, UnknownRoute,
        Utf8,
    };
    let reasons = [
        exact_location::Reason::Table,
        Syntax,
        Escape,
        Utf8,
        UnknownRoute,
        UnknownParameter,
        Duplicate,
        Missing,
        Type,
        Placement,
        Limit,
    ];
    let mut seed = 1209;
    let geometry_count = geometry(&mut seed);
    let mut t = Table {
        routes: vec![
            row("home", "/", None, true),
            row("detail", "/d/:id", Some(0), false),
            row("panel", "/p/:id", Some(1), false),
            row("other", "/other", None, true),
        ],
    };
    let ps = [
        StackPresentation::Push,
        StackPresentation::Push,
        StackPresentation::Sheet,
        StackPresentation::ModalOnCompact,
    ];
    let queries = vec!["q".to_string()];
    let splits = [SplitSpec {
        route: 0,
        width: 220,
        min_width: 600,
    }];
    let samples = [
        "/",
        "/other",
        "/d/1?q=a#view",
        "/d/2?q=b",
        "/d/%C3%A9",
        "/p/1",
        "/absent",
        "/d/1?q=c",
        "/d/1",
        "/d/1#fragment",
    ];
    let mut r = Router::default();
    let mut count = 0;
    let mut refused = 0;
    let mut projected = 0;
    let mut locations = 0;
    let mut displays = 0;
    let mut publication = 0;
    for i in 0..1_000_000 {
        if i % 100 == 0 {
            t.routes[1].allowed_values = (i % 200 == 0).then(|| vec!["1".into(), "2".into()]);
            t.check().unwrap();
            let (start, error) = Router::launch(&t, "/");
            assert_eq!(error, None);
            assert!(top(&start).is_some());
            r = start;
        }
        let width = if i % 2 == 0 { 599 } else { 600 };
        let geom = ViewportGeometry::new(width, i % 5 == 1);
        let op = draw(&mut seed) % 7 + 1;
        let arg = if op == 4 {
            ["home", "other", "unknown"][i % 3]
        } else {
            samples[draw(&mut seed) as usize % samples.len()]
        };
        let root = if i % 3 == 0 {
            u64::MAX
        } else {
            r.next.saturating_sub(1)
        };
        let mut a = wire::Args {
            op,
            arg,
            root,
            width,
            ..Default::default()
        };
        let (want, err) = match op {
            1 => go(&t, r.clone(), arg),
            2 if i % 3 == 0 => replace(&t, r.clone(), arg),
            2 => {
                a.queries = &queries;
                replace_entity(&t, r.clone(), arg, &["q"])
            }
            3 => reset(&t, r.clone(), arg),
            4 => select(&t, r.clone(), arg),
            5 => back(&t, r.clone()),
            6 => dismiss_group(&t, r.clone(), root),
            _ => {
                a.presentations = &ps;
                dismiss(&t, r.clone(), &ps, geom.width_class())
            }
        };
        let got = a.change(&t, &r);
        assert_eq!(got, want, "transition {i} op {op} arg {arg} {r:?}");
        count += 1;
        refused += usize::from(err.is_some());
        r = want;
        assert_eq!(route_top(&r), top(&r), "top {i}");
        if let Some(e) = top(&r) {
            assert_eq!(route_location(e), e.location());
            locations += 1;
        }
        let err = exact_location::Refusal {
            reason: reasons[i % reasons.len()],
            detail: arg.to_owned(),
            fix: if i % 3 == 0 { "try Ω" } else { "" },
        };
        let display = err.to_string();
        assert_eq!(route_error(err), display);
        displays += 1;
        let mut pool = Names::default();
        let active = pool.name(&r.tab);
        let (labels, tabs): (Vec<_>, Vec<_>) = t
            .routes
            .iter()
            .map(|q| (pool.name(&q.name), q.tab as u32))
            .unzip();
        let (names, counts): (Vec<_>, Vec<_>) = r
            .tabs
            .iter()
            .map(|q| (pool.name(&q.name), q.stack.len() as u32))
            .unzip();
        let interval = k::ce_routes_orders(
            active,
            &labels,
            &tabs,
            &names,
            &counts,
            &mut vec![0; names.len()],
        )
        .unwrap();
        let projected_rows = project_stacks_for_viewport(&t, &r, &ps, &splits, geom);
        let placeholder = i % 4 != 0;
        let layout = active_split_layout(
            &r,
            &projected_rows,
            &splits,
            geom,
            0,
            width,
            false,
            placeholder,
        );
        let packet = wire::Args {
            width,
            dual: geom.dual_screen,
            placeholder,
            presentations: &ps,
            splits: &splits,
            ..Default::default()
        }
        .project(&t, &r);
        assert_eq!(
            (packet[3], packet[4]),
            layout
                .placeholder
                .map(|(r, c)| (r as u64, c as u64))
                .unwrap_or_default()
        );
        assert_eq!(packet[5] as usize, projected_rows.len());
        assert_eq!(interval, (packet[1] << 32) | packet[2]);
        let n = projected_rows.len();
        assert!(n > 0);
        let mut state = [0; 7];
        let mut rows = vec![k::CeRoutesVisit::default(); n + 1];
        for native in [true, false] {
            assert!(k::ce_routes_index(
                native,
                &packet,
                &[2],
                &mut vec![0; n],
                &mut rows,
                &mut state
            )
            .unwrap());
            assert_eq!(
                state[0] as usize,
                n + usize::from(layout.placeholder.is_some())
            );
            let held = &rows[..state[0] as usize];
            let mut text = String::new();
            let urls: Vec<_> = r
                .tabs
                .iter()
                .flat_map(|t| &t.stack)
                .map(|v| {
                    let first = text.len() as u32;
                    text.push_str(&v.url);
                    k::CeSpan {
                        first,
                        count: v.url.len() as u32,
                    }
                })
                .collect();
            let mut spans = vec![k::CeSpan::default(); held.len()];
            assert!(
                k::ce_routes_publication(held, &state, &urls, text.len() as u32, &mut spans)
                    .unwrap()
            );
            publication += 1;
            for (i, e) in held.iter().enumerate() {
                assert_eq!(k::ce_routes_visit_at(held, e.id).unwrap() as usize, i + 1);
                let span = spans[i];
                let url = r
                    .tabs
                    .iter()
                    .flat_map(|t| &t.stack)
                    .find(|v| v.id == e.id)
                    .map_or("", |v| v.url.as_str());
                assert_eq!(
                    &text[span.first as usize..(span.first + span.count) as usize],
                    url
                );
            }
            assert!(held.windows(2).all(|p| p[0].id < p[1].id));
            for (j, v) in projected_rows.iter().enumerate() {
                let e = held.iter().find(|e| e.id == v.visit_id).unwrap();
                assert_eq!(
                    (e.origin, e.route, e.column, e.group),
                    (
                        (j + 1) as u32,
                        v.route,
                        v.column as u32,
                        v.modal_group
                            .map_or(0, |g| g.saturating_add(1).min(u32::MAX as u64) as u32)
                    )
                );
                assert_eq!(e.order, if native { v.order } else { j as u32 });
                assert_eq!(e.stack, if native { v.presented_stack } else { 0 });
                let pushed = match v.modal_group {
                    None => v.order > 0,
                    Some(g) => projected_rows[..j]
                        .iter()
                        .any(|old| old.modal_group == Some(g)),
                };
                assert_eq!(
                    held.iter().find(|row| row.origin == 0).map(|row| row.stack),
                    layout
                        .placeholder
                        .map(|_| if native { packet[0] as u32 } else { 0 })
                );
                assert_eq!(e.pushed, (native && pushed) as u32);
            }
            projected += 1;
        }
    }
    let fences = fence_cases::fences();
    println!("{geometry_count} {count} {refused} {projected} {locations} {fences} {displays} {publication}");
}
