extern crate stock as exact_motion;
use stock::animation::{self, Role, Slots};
use stock::{
    Animation, Animations, Direction, Easing, FillMode, Keyframes, ParseError, Property,
    Transitions, Value,
};
include!("anim_rows.rs");
include!("animation_parse_cases.rs");

fn byte(n: u8) {
    print!("{n:02x}")
}
fn u(n: usize) {
    print!("{:08x}", (n as u32).swap_bytes())
}
fn f(x: f64) {
    print!("{:016x}", x.to_bits().swap_bytes())
}
fn text(s: &str) {
    u(s.len());
    for c in s.bytes() {
        byte(c)
    }
}
fn outcome(e: Option<&ParseError>) {
    use ParseError::*;
    let Some(e) = e else {
        byte(0);
        return;
    };
    byte(match e {
        BadShape(_) => 5,
        BadTime(_) => 3,
        BadArguments { .. } => 6,
        BadValue(_) => 7,
        InvalidAnimation(_) => 8,
        SpringInAnimation(_) => 9,
        _ => unreachable!(),
    });
    text(&e.to_string());
}
fn curve(e: &Easing) {
    let mut r = Rows::default();
    r.curve(e);
    u(r.curves.len());
    for x in r.curves {
        f(x)
    }
}
fn rule(a: &Animation) {
    text(&a.name);
    for x in [
        a.duration,
        a.delay,
        a.iterations,
        a.direction as u8 as f64,
        a.fill as u8 as f64,
        a.paused as u8 as f64,
    ] {
        f(x)
    }
    curve(&a.easing);
}
fn observe_list(s: &str) -> Result<Animations, ParseError> {
    let r = Animations::parse(s);
    byte(0);
    text(s);
    outcome(r.as_ref().err());
    if let Ok(a) = &r {
        text(&a.css());
        u(a.0.len());
        for item in &a.0 {
            rule(item)
        }
    }
    println!();
    r
}
fn observe_frames(s: &str) -> Result<Keyframes, ParseError> {
    let r = Keyframes::parse(s);
    byte(1);
    text(s);
    outcome(r.as_ref().err());
    if let Ok(k) = &r {
        text(&k.css());
        u(k.0.len());
        for frame in k.0.iter() {
            f(frame.offset);
            if let Some(e) = &frame.easing {
                curve(e)
            } else {
                u(0)
            }
            u(frame.values.len());
            u(frame.dark.len());
            let mut packed = Rows::default();
            packed.entries(&frame.values);
            packed.entries(&frame.dark);
            for v in packed.values {
                f(v)
            }
        }
    }
    println!();
    r
}
trait Field {
    fn capture_field(&mut self, name: &str, value: &str) -> Result<(), ParseError>;
}
impl Field for Animation {
    fn capture_field(&mut self, name: &str, value: &str) -> Result<(), ParseError> {
        byte(2);
        text(value);
        text(name);
        rule(self);
        let r = self.set_longhand(name, value);
        outcome(r.as_ref().err());
        rule(self);
        println!();
        r
    }
}
#[derive(Default)]
struct CaptureSlots(Slots, Vec<String>);
impl CaptureSlots {
    fn take(&mut self, w: &str) -> Option<Role> {
        self.1.push(w.into());
        let role = self.0.take(w);
        byte(3);
        u(self.1.len());
        for x in &self.1 {
            text(x)
        }
        byte(role.map_or(0, |r| r as u8 + 1));
        println!();
        role
    }
}
fn capture_easing(s: &str) -> bool {
    let v = animation::is_easing(s);
    byte(4);
    text(s);
    byte(v as u8);
    println!();
    v
}
fn main() {
    cases::run();
    stock::color::css::link_wide();
    for s in [
        "",
        "a, b, c, d, e, f, g, h",
        "a,b,c,d,e,f,g,h,i",
        "a,b,c,d,e,f,g,h,i,j 1s 2s 3s",
        "x 1s ease 1s 2 normal both paused extra",
        "x 2 3",
        "x reverse alternate",
        "x paused paused",
        "2s 'a:b'",
        "2s 'none'",
        "2s 'NONE'",
        "x spring(1,2,3)",
        "b linear(.1, .6 45% 55%, 1)",
        "a 2s steps(1, jump-none)",
        "b 1s steps(3,end,)",
        "1.2s -exact-spring() abc",
        "a 2s cubic-bezier(.2,.123456789,.6,.3)",
    ] {
        let _ = observe_list(s);
    }
    for s in ["", "from{color:light-dark(red, blue);box-shadow:1px 2px light-dark(black, white)}", "to{fill:light-dark(red,blue)}100%{opacity:1;fill:white}", "50%,to{color:oklab(0.6 0.1 0.2);background-color:rgba(0,0,0,.25);-exact-tint-color:green}", "0%{opacity:0;animation-timing-function:linear(0,.3 30%,1)}from{opacity:1;animation-timing-function:linear(0,.3 30%,1)}", "-0%{r:1;animation-timing-function:linear}from{r:2}", "to{opacity:30%;font-stretch:semi-expanded;scale:180%;translate:2% 4px;rotate:1deg;stroke-dashoffset:3px;cx:4;cy:5}", "to{font-variation-settings:'wdth' 1,'GRAD' 4,'wdth' 5}", "from{box-shadow:2px 3px -4px green}", "to{translate:1 2 3}", "to{font-stretch:4}", "to{color:light-dark(red)}","to{animation-timing-function:steps(0)}", "from{rotate:0}to{rotate:90deg}", "to{opacity:1;opacity:0}", "to{box-shadow:none;box-shadow:0 0 3px blue}"]{
        let _=observe_frames(s);
    }
    for (key, val) in [
        ("bad", "3"),
        ("animation-duration", "-1s"),
        ("animation-name", "revert"),
        ("animation-name", "'a b'"),
        ("animation-play-state", "no"),
        ("animation-fill-mode", "auto"),
        ("animation-timing-function", "steps(0)"),
        ("animation-timing-function", "linear(0, 1)"),
        ("animation-direction", "reverse"),
    ] {
        let _ = Animation::default().capture_field(key, val);
    }
    let mut seed = 1193u32;
    for i in 0..48 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let _ = observe_list(&format!(
            "r{i} {}ms steps({}, end) -{}ms {} alternate",
            seed % 3000,
            i + 1,
            seed % 200,
            seed % 20
        ));
        let _ = observe_frames(&format!(
            "{}%{{opacity:{}%;translate:{}px {}%;box-shadow:1px 2px #{:06x}}}",
            seed % 101,
            seed % 100,
            seed % 60,
            seed % 90,
            seed & 0xffffff
        ));
    }
    for key in 0..29 {
        let p = match key {
            27 => Property::Layout,
            28 => Property::D,
            _ => Property::ALL[key],
        };
        let v = Value::four(12.125, 2., -3., 1.);
        byte(5);
        byte(key as u8);
        text(&animation::value_css(p, v));
        println!();
    }
    for v in 0..16u8 {
        let mut a = Animations::parse("a,b,c,d").unwrap();
        let frames = Keyframes::default();
        let mut names = String::new();
        let dropped = a.resolve(|name| {
            let j = names.len();
            names.push_str(name);
            (v & (1 << j) != 0).then_some(&frames)
        });
        byte(6);
        byte(v);
        text(&names);
        text(&dropped.join(""));
        text(&a.0.iter().map(|a| a.name.as_str()).collect::<String>());
        println!();
    }
}
