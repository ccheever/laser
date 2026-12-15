use super::{Vm, OS_LAUNCH};
#[allow(unused_imports)]
mod k {
    include!(concat!(env!("S"), "/time/time.rs"));
}
pub fn agent_seed(value: Option<String>) -> Result<f64, String> {
    let n = k::os_seed(
        value.as_deref().unwrap_or_default().as_bytes(),
        value.is_some(),
    )
    .unwrap();
    if n <= u32::MAX as u64 {
        Ok(n as f64)
    } else {
        let input = value.unwrap();
        // One ASCII control byte expands to at most six bytes.
        let mut bytes = vec![0; input.len() * 6 + 96];
        let len = k::os_seed_message(input.as_bytes(), &mut bytes).unwrap();
        assert_ne!(len, u32::MAX);
        bytes.truncate(len as usize);
        Err(String::from_utf8(bytes).unwrap())
    }
}
fn locale(s: &str, fallback: bool) -> String {
    let mut out = vec![0; s.len() + 5];
    let n = k::os_locale(s.as_bytes(), fallback, &mut out).unwrap();
    out.truncate(n as usize);
    String::from_utf8(out).unwrap()
}
fn posix_locale(s: &str) -> String {
    locale(s, true)
}
pub fn posix_locales(env: impl Fn(&str) -> Option<String>) -> (String, String) {
    let one = |key, fallback| {
        let mut vars: [String; 4] = Default::default();
        let mut i = 0;
        for name in ["LC_ALL", key, "LANG"] {
            i += 1;
            vars[i] = env(name).unwrap_or_default();
            let chosen =
                k::os_category(vars[1].as_bytes(), vars[2].as_bytes(), vars[3].as_bytes()).unwrap();
            if chosen != 0 {
                i = chosen as usize;
                break;
            }
        }
        locale(&vars[i as usize], fallback)
    };
    (one("LC_MESSAGES", true), one("LC_TIME", false))
}
impl WallTime {
    pub fn validate(self) -> Result<(), TimeError> {
        k::os_wall(self.epoch_at_zero.to_bits(), self.utc_offset.to_bits())
            .unwrap()
            .then_some(())
            .ok_or(TimeError::InvalidTime)
    }
    pub fn field(self, name: &str) -> Option<Value> {
        match k::os_field(name.as_bytes(), false).unwrap() {
            1 => Some(Value::Number(self.epoch_at_zero)),
            2 => Some(Value::Number(self.utc_offset)),
            _ => None,
        }
    }
}
impl Place {
    pub fn launched(text: &str) -> Option<Self> {
        let mut c = [0; 5];
        let bits = k::os_launched(text.as_bytes(), &mut c).unwrap();
        if bits == u64::MAX {
            return None;
        }
        let [a, b, _, f, d] = c.map(|i| i as usize);
        Some(Self {
            locale: text[..a].into(),
            time_zone: text[a + 1..b].into(),
            seed: f64::from_bits(bits),
            format_locale: text[f..d].into(),
        })
    }
    pub fn validate(&self) -> Result<(), TimeError> {
        k::os_place(
            self.locale.as_bytes(),
            self.time_zone.as_bytes(),
            self.format_locale.as_bytes(),
            self.seed.to_bits(),
        )
        .unwrap()
        .then_some(())
        .ok_or(TimeError::InvalidPlace)
    }
    pub fn field(&self, name: &str) -> Option<Value> {
        match k::os_field(name.as_bytes(), self.format_locale.is_empty()).unwrap() {
            3 => Some(Value::str(&self.locale)),
            4 => Some(Value::str(&self.format_locale)),
            6 => Some(Value::str(&self.time_zone)),
            7 => Some(Value::Number(self.seed)),
            _ => None,
        }
    }
}
pub fn reads_wall_clock(plan: &exact_plan::Plan) -> bool {
    let v = Vm::new();
    let resources = v.vec(
        0,
        plan.resources
            .iter()
            .map(|r| u32::from(k::os_source(plan.str(r.source).as_bytes()).unwrap())),
    );
    v.call(48, &[resources]) != 0
}
impl Default for Place {
    fn default() -> Self {
        let v = Vm::new();
        Self {
            locale: v.string(v.call(49, &[1])),
            time_zone: v.string(v.call(49, &[2])),
            seed: f64::from_bits(v.load(v.call(49, &[3]))),
            format_locale: v.string(v.call(49, &[4])),
        }
    }
}
thread_local! {static TLS:Vm=Vm::new();}
pub fn launching<T>(time: Option<WallTime>, boot: impl FnOnce() -> T) -> T {
    launching_with(
        Launch {
            time,
            ..Launch::NONE
        },
        boot,
    )
}
pub fn launching_with<T>(launch: Launch, boot: impl FnOnce() -> T) -> T {
    enter(launch, false, boot)
}
pub fn without_launch_time<T>(boot: impl FnOnce() -> T) -> T {
    enter(Launch::NONE, true, boot)
}
fn enter<T>(launch: Launch, place_only: bool, boot: impl FnOnce() -> T) -> T {
    struct Restore;
    impl Drop for Restore {
        fn drop(&mut self) {
            TLS.with(|v| v.call(38, &[]));
        }
    }
    TLS.with(|v| {
        let base = v.call(46, &[]);
        let t = launch.time.filter(|x| x.validate().is_ok()).map_or(0, |x| {
            v.block(&[v.number(x.epoch_at_zero), v.number(x.utc_offset)])
        });
        let p = launch
            .place
            .filter(|x| x.validate().is_ok())
            .map_or(0, |x| {
                v.block(&[
                    v.text(&x.locale),
                    v.text(&x.time_zone),
                    v.number(x.seed),
                    v.text(&x.format_locale),
                ])
            });
        let c = launch
            .clock
            .filter(|x| k::os_clock(x.to_bits()).unwrap())
            .map_or(0, |x| v.number(x));
        let w = launch.window_name.map_or(0, |s| v.text(&s));
        let frame = v.block(&[0, t, p, c, w, launch.rooted as u32, base]);
        v.call(37, &[frame, place_only as u32]);
    });
    let _guard = Restore;
    boot()
}
pub fn current_launch() -> Launch {
    TLS.with(|v| {
        let f = v.get(OS_LAUNCH);
        if f == 0 {
            return Launch::NONE;
        }
        let t = v.get(f + 1);
        let p = v.get(f + 2);
        let c = v.get(f + 3);
        let w = v.get(f + 4);
        let num = |p| f64::from_bits(v.load(v.get(p)));
        Launch {
            time: (t != 0).then(|| WallTime {
                epoch_at_zero: num(t),
                utc_offset: num(t + 1),
            }),
            place: (p != 0).then(|| Place {
                locale: v.string(v.get(p)),
                time_zone: v.string(v.get(p + 1)),
                seed: num(p + 2),
                format_locale: v.string(v.get(p + 3)),
            }),
            clock: (c != 0).then(|| num(f + 3)),
            window_name: (w != 0).then(|| v.string(w)),
            rooted: v.get(f + 5) != 0,
        }
    })
}
pub fn launch_clock() -> f64 {
    current_launch().clock.unwrap_or_default()
}
pub fn launch_time() -> WallTime {
    current_launch().time.unwrap_or_default()
}
pub fn launch_place() -> Option<Place> {
    current_launch().place
}
pub fn launch_window_name() -> String {
    current_launch().window_name.unwrap_or_else(|| {
        let v = Vm::new();
        v.string(v.call(49, &[]))
    })
}
pub fn launch_rooted() -> bool {
    current_launch().rooted
}
pub fn extending_launch<T>(
    update: impl FnOnce(&mut Launch) -> Result<(), String>,
    boot: impl FnOnce() -> T,
) -> Result<T, String> {
    let mut launch = current_launch();
    update(&mut launch)?;
    Ok(launching_with(launch, boot))
}
