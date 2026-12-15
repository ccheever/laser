use crate::k;
use exact_gpu_device::Capabilities;
const TIERS: [RenderScale; 5] = [
    RenderScale::Min,
    RenderScale::Low,
    RenderScale::Medium,
    RenderScale::High,
    RenderScale::Full,
];

impl RenderScale {
    pub fn factor(self) -> f32 {
        k::gh_factor(self as _).unwrap()
    }
    pub fn from_factor(factor: f32) -> Result<Self, Refusal> {
        TIERS
            .get(k::gh_from_factor(factor).unwrap() as usize)
            .copied()
            .ok_or_else(|| crate::refusal(8, ""))
    }
    pub fn from_thermal(thermal: Level) -> Self {
        TIERS[k::gh_from_thermal(thermal as _).unwrap() as usize]
    }
    pub fn scale_view_facts(self, facts: ViewFacts) -> Result<(ViewFacts, [u32; 2]), Refusal> {
        let res = k::gh_scale_view_facts(self as _, &crate::encode(facts)).unwrap();
        let v = res.facts;
        Ok((
            ViewFacts {
                points: [v.x, v.y],
                scale: v.scale,
                safe: [v.top, v.right, v.bottom, v.left],
            },
            crate::dimensions(res.size)?,
        ))
    }
}

impl WorldHaptic {
    pub fn new(kind: u8, intensity: f32, sharpness: f32) -> Self {
        let h = k::gh_haptic(kind, intensity, sharpness).unwrap();
        Self {
            kind: h.kind,
            intensity: h.intensity,
            sharpness: h.sharpness,
        }
    }
}
pub fn pressure_max_hz(
    memory: Level,
    thermal: Level,
    ceiling_hz: std::num::NonZeroU32,
) -> std::num::NonZeroU32 {
    k::gh_pressure_max_hz(memory as _, thermal as _, ceiling_hz.get())
        .unwrap()
        .try_into()
        .unwrap()
}
pub fn negotiate_capabilities<D, E>(
    required: Capabilities,
    optional: Capabilities,
    mut open: impl FnMut(Capabilities) -> Result<D, E>,
) -> Result<(D, Capabilities), E> {
    let plan = k::gh_negotiate_capabilities(required.0, optional.0).unwrap();
    let result = open(Capabilities(plan.request));
    let decision = k::gh_open_result(plan, required.0, result.is_ok()).unwrap();
    let caps = Capabilities(decision.request);
    let device = if decision.retry { open(caps)? } else { result? };
    Ok((device, caps))
}
