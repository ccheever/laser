// The caller owns provider objects. Only K can publish the association
// between an admitted plan, its links, its counts and its settings.
use super::*;
use super::port::native::ffi;
use exact_core::layout_seam::SessionInputs;
use exact_core_data::{host_facts::HostFacts, kept::KeptImage};
use exact_core_eval::routes::ViewportGeometry;

pub fn boot_selected(
    p: impl crate::IntoPlan, id: impl Into<SessionInputs>, space: Constraints,
    location: &str, now_ms: f64, links: crate::Links,
) -> Result<Session, String> {
    boot_linked::<true, { u32::MAX }>(p, id, space, location, now_ms, links)
}

pub fn boot_product<const DATA: bool>(
    p: impl crate::IntoPlan, id: impl Into<SessionInputs>, space: Constraints,
    location: &str, now_ms: f64, links: crate::Links,
) -> Result<Session<DATA>, String> {
    boot_linked::<DATA, { u32::MAX }>(p, id, space, location, now_ms, links)
}

pub fn boot_linked<const DATA: bool, const SELECT: u32>(
    p: impl crate::IntoPlan, id: impl Into<SessionInputs>, space: Constraints,
    location: &str, now_ms: f64, links: crate::Links,
) -> Result<Session<DATA, SELECT>, String> {
    Admitted::<DATA, SELECT>::admit(p, links, Some(now_ms))?.boot(id, space, location, now_ms)
}

pub(super) fn launchable(now_ms: f64, links: crate::Links) -> Result<(), String> {
    let code = ffi::cp_session_launchable(now_ms.to_bits(), links.style_column.is_some()).unwrap();
    if code == 0 { return Ok(()); }
    Err(boot_error(code))
}

fn boot_error(code: u32) -> String {
    let mut dst = [0; 64];
    let len = ffi::cp_session_boot_error(code, &mut dst).unwrap();
    String::from_utf8(dst[..len as usize].to_vec()).unwrap()
}

// The ABI table is local to this object. Field numbers identify
// heterogeneous host loans, and zero means no loan has been published.
const PLAN: u32 = 1;
const LINKS: u32 = 2;
const COUNTS: u32 = 3;
#[cfg(not(exact_core_no_std))]
const STORE: u32 = 4;
#[cfg(not(exact_core_no_std))]
type Settings = alloc::sync::Arc<dyn hooks::RootSettings>;

enum Loan<'a> {
    Plan(&'a crate::PlanRef),
    Links(&'a crate::Links),
    Counts(&'a crate::Counts),
    #[cfg(not(exact_core_no_std))]
    Settings(&'a Settings),
}

pub struct Admitted<const DATA: bool, const SELECT: u32> {
    opaque: [u32; 5],
    plan: crate::PlanRef,
    links: crate::Links,
    counts: crate::Counts,
    #[cfg(not(exact_core_no_std))]
    store: Option<Settings>,
}

impl<const DATA: bool, const SELECT: u32> Admitted<DATA, SELECT> {
    pub fn new(p: impl crate::IntoPlan, links: crate::Links) -> Result<Self, String> {
        Self::admit(p, links, None)
    }

    fn admit(p: impl crate::IntoPlan, links: crate::Links, launch: Option<f64>) -> Result<Self, String> {
        let mut opaque = [0; 5];
        let mut input = Some(p);
        let mut plan = None;
        let mut admission: Option<crate::Admission> = None;
        let mut error = None;
        #[cfg(test)]
        if std::env::var("CP_BOOT_FAULT").as_deref() == Ok("admit") {
            return Err("skipped admission".into());
        }
        let mut step = ffi::cp_session_boot_enter(
            launch.is_some(), launch.unwrap_or_default().to_bits(), links.style_column.is_some(),
            LINKS, &mut opaque,
        ).unwrap();
        loop {
            let response = match step {
                1 => {
                    plan = Some(input.take().unwrap().into_plan());
                    Ok(PLAN)
                }
                2 => links.admit_linked::<DATA, SELECT>(plan.as_ref().unwrap()).map(|result| {
                    admission = Some(result);
                    COUNTS
                }),
                3 => crate::require_supported::<SELECT>(admission.as_ref().unwrap()).map(|_| COUNTS),
                4 => return Ok(Self {
                    opaque,
                    plan: plan.unwrap(),
                    links,
                    counts: admission.unwrap().used,
                    #[cfg(not(exact_core_no_std))]
                    store: None,
                }),
                5 => return Err(error.unwrap()),
                6 | 7 => return Err(boot_error(step - 5)),
                _ => panic!("bad admission request {step}"),
            };
            let handle = response.unwrap_or_else(|e| { error = Some(e); 0 });
            step = ffi::cp_session_admit(step, handle, &mut opaque).unwrap();
        }
    }

    fn member(&self, field: u32) -> Option<Loan<'_>> {
        let handle = ffi::cp_session_admitted(&self.opaque, field).unwrap();
        #[cfg(all(test, not(exact_core_no_std)))]
        let handle = if field == STORE && std::env::var("CP_BOOT_FAULT").as_deref() == Ok("reply") {
            0
        } else {
            handle
        };
        match handle {
            0 => None,
            PLAN => Some(Loan::Plan(&self.plan)),
            LINKS => Some(Loan::Links(&self.links)),
            COUNTS => Some(Loan::Counts(&self.counts)),
            #[cfg(not(exact_core_no_std))]
            STORE => Some(Loan::Settings(self.store.as_ref().unwrap())),
            _ => panic!("unknown admission loan {handle}"),
        }
    }

    pub(super) fn plan_ref(&self) -> &crate::PlanRef {
        let Some(Loan::Plan(p)) = self.member(PLAN) else { panic!("no admitted plan") };
        p
    }
    pub fn plan(&self) -> &Plan {
        self.plan_ref()
    }
    pub(super) fn links(&self) -> crate::Links {
        let Some(Loan::Links(links)) = self.member(LINKS) else { panic!("no admitted links") };
        *links
    }
    pub fn used(&self) -> &crate::Counts {
        let Some(Loan::Counts(used)) = self.member(COUNTS) else { panic!("no admitted counts") };
        used
    }

    #[cfg(not(exact_core_no_std))]
    pub(super) fn attach(&mut self, store: Settings) {
        assert_eq!(ffi::cp_session_admit(4, STORE, &mut self.opaque).unwrap(), 4);
        self.store = Some(store);
    }
    #[cfg(not(exact_core_no_std))]
    pub(super) fn settings(&self) -> Option<&Settings> {
        match self.member(STORE) {
            None => None,
            Some(Loan::Settings(store)) => Some(store),
            _ => panic!("invalid store loan"),
        }
    }

    pub fn boot(
        &self, id: impl Into<SessionInputs>, space: Constraints, location: &str, now_ms: f64,
    ) -> Result<Session<DATA, SELECT>, String> {
        self.launch(0, id.into(), space, location, now_ms, None, None, None, None)
    }

    pub fn boot_with_facts(
        &self, id: impl Into<SessionInputs>, space: Constraints, location: &str, now_ms: f64,
        facts: Option<HostFacts>,
    ) -> Result<Session<DATA, SELECT>, String> {
        self.launch(1, id.into(), space, location, now_ms, None, None, facts, None)
    }

    pub fn boot_with_options(
        &self, id: impl Into<SessionInputs>, space: Constraints, location: &str, now_ms: f64,
        rooted: Option<crate::LaunchRoute>, split: ViewportGeometry, facts: Option<HostFacts>,
    ) -> Result<Session<DATA, SELECT>, String> {
        self.launch(2, id.into(), space, location, now_ms, rooted, Some(split), facts, None)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn boot_with_kept(
        &self, id: impl Into<SessionInputs>, space: Constraints, location: &str, now_ms: f64,
        rooted: Option<crate::LaunchRoute>, split: ViewportGeometry, facts: Option<HostFacts>,
        kept: Option<&KeptImage>,
    ) -> Result<Session<DATA, SELECT>, String> {
        self.launch(3, id.into(), space, location, now_ms, rooted, Some(split), facts, kept)
    }

    #[allow(clippy::too_many_arguments)]
    fn launch(
        &self, entry: u32, inputs: SessionInputs, space: Constraints, location: &str, now_ms: f64,
        rooted: Option<crate::LaunchRoute>, split: Option<ViewportGeometry>,
        facts: Option<HostFacts>, kept: Option<&KeptImage>,
    ) -> Result<Session<DATA, SELECT>, String> {
        let offered = u32::from(facts.is_some()) | (u32::from(split.is_some()) << 1)
            | (u32::from(rooted.is_some()) << 2) | (u32::from(kept.is_some()) << 3);
        #[cfg(test)]
        if std::env::var("CP_BOOT_FAULT").as_deref() == Ok("launch") {
            return Err("skipped launch".into());
        }
        let answer = ffi::cp_session_boot(&self.opaque, entry, offered, space.width).unwrap();
        let geometry = if answer & 2 != 0 {
            split.unwrap()
        } else {
            ViewportGeometry::new((answer >> 32) as u32, false)
        };
        if std::env::var_os("CP_BOOT_TRACE").is_some() {
            std::eprintln!("K boot {entry} {offered} {} {}", answer as u32, geometry.width_px);
        }
        mount::boot_admitted::<DATA, SELECT, false>(
            self, inputs, space, location, now_ms, rooted.filter(|_| answer & 4 != 0),
            geometry, facts.filter(|_| answer & 1 != 0), kept.filter(|_| answer & 8 != 0), None,
        )
    }
}
