// Compile the original boot module unchanged. Capture exactly the
// arguments it passes to mount, stopping before layout or a host call.
use super::{IntoPlan, Plan, PlanRef, StyleColumn, record};
use exact_core::layout_seam::Constraints;
use exact_core_data::{host_facts::HostFacts, kept::KeptImage};
use exact_core_eval::routes::ViewportGeometry;
use std::cell::Cell;
extern crate alloc;

mod hooks {
    pub use exact_core_plan::RootSettings;
}

include!("max_clock.rs");
#[path = "stock_boot.rs"]
mod boot;

struct Session<const DATA: bool = true, const SELECT: u32 = {u32::MAX}> {
    flags: u64,
    width: u32,
}

mod mount {
    use super::*;
    pub(super) fn boot_admitted<const D: bool, const S: u32, const C: bool>(
        a: &boot::Admitted<D, S>, _: exact_core::layout_seam::SessionInputs, _: Constraints,
        _: &str, _: f64, rooted: Option<crate::LaunchRoute>, split: ViewportGeometry,
        facts: Option<HostFacts>, kept: Option<&KeptImage>, carry: Option<()>,
    ) -> Result<Session<D,S>, String> {
        assert!(!C && carry.is_none());
        assert!(std::ptr::eq(a.plan(), &*a.plan));
        assert!(std::ptr::eq(a.used(), &a.used));
        if split.dual_screen {
            assert_eq!(split, ViewportGeometry::with_hinge(901, true, 430, 9));
        } else {
            assert!(split.hinge.is_none());
        }
        let flags = u64::from(facts.is_some()) | (u64::from(split.dual_screen) << 1)
            | (u64::from(rooted.is_some()) << 2) | (u64::from(kept.is_some()) << 3);
        Ok(Session { flags, width: split.width_px })
    }
}

struct Observed<'a>(&'a PlanRef, &'a Cell<u64>);

impl IntoPlan for Observed<'_> {
    fn into_plan(self) -> PlanRef {
        self.1.set(self.1.get() + 1);
        self.0.clone()
    }
}

pub(super) fn cases(p: &Plan) {
    let plan = p.into_plan();
    let links = exact_core_link::dynamic(StyleColumn::Web);
    let conversions = Cell::new(0);
    let a = boot::Admitted::<true, { u32::MAX }>::new(Observed(&plan, &conversions), links).unwrap();
    assert_eq!(a.used(), &exact_core_link::admit(&plan).unwrap().used);
    assert!(std::ptr::eq(a.plan(), &*plan));
    let split = ViewportGeometry::with_hinge(901, true, 430, 9);
    let seed = KeptImage::default();
    for width in [i32::MIN, -1, 0, 63, 64, 65, 390 * 64, i32::MAX] {
        let space = Constraints::new(width, 800 * 64);
        for entry in 0..4 {
            for offered in 0..16 {
                let facts = (offered & 1 != 0).then(HostFacts::default);
                let rooted = (offered & 4 != 0).then(|| links.routes.unwrap().launch);
                let kept = (offered & 8 != 0).then_some(&seed);
                let image = match entry {
                    0 => a.boot(1, space, "/", 0.),
                    1 => a.boot_with_facts(1, space, "/", 0., facts),
                    2 => a.boot_with_options(1, space, "/", 0., rooted, split, facts),
                    _ => a.boot_with_kept(1, space, "/", 0., rooted, split, facts, kept),
                }.unwrap();
                record("admission", 126, "", &[split.width_px.into()], &[entry, offered, space.width as u32 as u64, 0, 1, 0],
                    0, &[image.flags, image.width.into(), conversions.get()]);
            }
        }
    }
    assert_eq!(conversions.get(), 1);
    let space = Constraints::new(390*64, 800*64);
    for linked in 1..=3 {
        for column in [false, true] {
            for time in [f64::NAN, -1., -0., 0., MAX_CLOCK, MAX_CLOCK+1., f64::INFINITY] {
                let product = if column { links } else { exact_core_link::DYNAMIC };
                conversions.set(0);
                let input = Observed(&plan, &conversions);
                let result = match linked {
                    1 => boot::boot_selected(input, 1, space, "/", time, product),
                    2 => boot::boot_product::<true>(input, 1, space, "/", time, product),
                    _ => boot::boot_linked::<true, {u32::MAX}>(input, 1, space, "/", time, product),
                };
                let args = [0, 0, space.width as u64, time.to_bits(), u64::from(column), linked];
                match result {
                    Ok(s) => record("admission", 126, "", &[], &args, 0,
                        &[s.flags, s.width.into(), conversions.get()]),
                    Err(e) => record("admission", 126, &e, &[], &args, 1, &[conversions.get()]),
                }
            }
        }
    }
}

// Exercise the complete public path separately from argument capture.
// The same process runs against stock and the mounted K library.
pub(super) fn live() {
    let source = include_str!(concat!(env!("CP_FIXTURES"), "/state.contract"));
    let p = PlanRef::new(contract::compile(source).unwrap());
    let links = exact_core_link::dynamic(StyleColumn::Web);
    let conversions = Cell::new(0);
    let a = exact_core_plan::Admitted::<true, { u32::MAX }>::new(
        Observed(&p, &conversions), links,
    ).unwrap();
    assert!(std::ptr::eq(a.plan(), &*p));
    assert_eq!(a.used(), &exact_core_link::admit(&p).unwrap().used);
    let space = Constraints::new(390 * 64, 800 * 64);
    let split = ViewportGeometry::with_hinge(901, true, 430, 9);
    let seed = KeptImage::default();
    let route = Some(links.routes.unwrap().launch);
    for entry in 0..4 {
        let facts = Some(HostFacts::default());
        let session = match entry {
            0 => a.boot(1, space, "/", 0.),
            1 => a.boot_with_facts(1, space, "/", 0., facts),
            2 => a.boot_with_options(1, space, "/", 0., route, split, facts),
            _ => a.boot_with_kept(1, space, "/", 0., route, split, facts, Some(&seed)),
        }.unwrap();
        assert_eq!(session.now(), 0.);
        assert_eq!(conversions.get(), 1);
    }
    for kind in 1..=3 {
        for now in [f64::NAN, 1.] {
            conversions.set(0);
            let plan = Observed(&p, &conversions);
            let outcome = match kind {
                1 => exact_core_plan::boot_selected(plan, 1, space, "/", now, links),
                2 => exact_core_plan::boot_product::<true>(plan, 1, space, "/", now, links),
                _ => exact_core_plan::boot_linked::<true, { u32::MAX }>(plan, 1, space, "/", now, links),
            };
            let reference = boot::boot_selected(&p, 1, space, "/", now, links);
            assert_eq!(outcome.as_ref().err(), reference.as_ref().err());
            assert_eq!(conversions.get(), u64::from(reference.is_ok()));
        }
    }
}
