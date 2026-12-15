//! Project K's animation and keyframe rows onto the public Rust types.
use super::{
    checked, k, unpack, Animation, Animations, Direction, Easing, FillMode, Keyframe, Keyframes,
    Property, Rows, Value,
};
use crate::{parse::ParseError, transition::TimingFunction};
use std::borrow::Cow;
use std::sync::atomic::{AtomicBool, Ordering};

// DECLARATIONS

static LINKED: AtomicBool = AtomicBool::new(!cfg!(target_arch = "wasm32"));
/// Publish availability of the CSS grammar.
pub fn link() {
    LINKED.store(k::motion_animation_parse_link().unwrap(), Ordering::Release);
}

fn write(f: impl Fn(&mut [u8]) -> k::NumWrite) -> String {
    let mut bytes = vec![0; f(&mut []).needed as usize];
    let w = f(&mut bytes);
    assert_eq!(w.status, 0);
    String::from_utf8(bytes).unwrap()
}
fn error(code: u32, text: &str, key: &str, meta: &[u32]) -> ParseError {
    use ParseError::*;
    let part = &text[meta[0] as usize..(meta[0] + meta[1]) as usize];
    let message = || {
        write(|dst| {
            k::motion_anim_parse_message(code, text.as_bytes(), key.as_bytes(), meta, dst).unwrap()
        })
    };
    match code {
        3 | 10..=13 => crate::parse::error(code, part),
        9 => SpringInAnimation(part.into()),
        20..=35 => BadShape(message()),
        40..=53 => BadValue(message()),
        101..=208 => InvalidAnimation(checked(code - 100).unwrap_err()),
        _ => unreachable!("animation parser status {code}"),
    }
}
/// Match a timing-function token.
pub fn is_easing(s: &str) -> bool {
    k::motion_animation_parse_is_easing(s.as_bytes()).unwrap()
}
impl Slots {
    fn state(&self) -> u32 {
        self.times as u32
            | ((self.eased as u32) << 8)
            | ((self.counted as u32) << 9)
            | ((self.directed as u32) << 10)
            | ((self.filled as u32) << 11)
            | ((self.stated as u32) << 12)
            | ((self.named as u32) << 13)
    }
    fn load(&mut self, word: u32) -> Option<Role> {
        self.times = word as u8;
        self.eased = word & 256 != 0;
        self.counted = word & 512 != 0;
        self.directed = word & 1024 != 0;
        self.filled = word & 2048 != 0;
        self.stated = word & 4096 != 0;
        self.named = word & 8192 != 0;
        use Role::*;
        [
            None,
            Some(Time),
            Some(Easing),
            Some(Count),
            Some(Direction),
            Some(Fill),
            Some(Play),
            Some(Name),
        ][(word >> 24) as usize]
    }
    /// Consume an animation word.
    pub fn take(&mut self, word: &str) -> Option<Role> {
        self.load(k::motion_slots_take(self.state(), word.as_bytes()).unwrap())
    }
    /// Occupy a slot explicitly.
    pub fn fill(&mut self, role: Role) -> bool {
        self.load(k::motion_slots_fill(self.state(), role as u32).unwrap())
            .is_some()
    }
}
fn curve(row: &[f64]) -> Easing {
    let TimingFunction::Easing(e) = crate::parse::timing(row) else {
        unreachable!()
    };
    e
}
fn push(rows: &mut Rows, a: &Animation, first: usize, len: usize) {
    rows.curves.extend([
        first as f64,
        len as f64,
        a.duration,
        a.delay,
        a.iterations,
        a.direction as u8 as f64,
        a.fill as u8 as f64,
        a.paused as u8 as f64,
        0.,
    ]);
    rows.curve(&a.easing);
}
fn unpack_rule(text: &str, row: &[f64]) -> Animation {
    Animation {
        name: if row[8] != 0. {
            "none".into()
        } else {
            text[row[0] as usize..row[0] as usize + row[1] as usize].into()
        },
        duration: row[2],
        delay: row[3],
        iterations: row[4],
        direction: Direction::from_wire(row[5] as u8).unwrap(),
        fill: FillMode::from_wire(row[6] as u8).unwrap(),
        paused: row[7] != 0.,
        easing: curve(&row[6..]),
        keyframes: Keyframes::default(),
    }
}
impl Animation {
    /// Apply the K patch, then validate the changed record.
    pub fn set_longhand(&mut self, name: &str, value: &str) -> Result<(), ParseError> {
        let mut meta = [0; 9];
        let mut buf = Rows::default();
        push(&mut buf, self, 0, self.name.len());
        let mut patch = vec![0.; 17 + 2 * value.len()];
        let size = buf.curves.len().max(patch.len());
        buf.curves.resize(size, 0.);
        let status = k::motion_animation_set_longhand(
            name.as_bytes(),
            value.as_bytes(),
            &mut buf.curves,
            &mut patch,
            &mut meta,
        )
        .unwrap();
        if status != 0 {
            return Err(error(status, value, name, &meta));
        }
        let mut result = unpack_rule(if meta[7] == 0 { value } else { &self.name }, &buf.curves);
        result.keyframes = std::mem::take(&mut self.keyframes);
        *self = result;
        self.validate().map_err(ParseError::InvalidAnimation)
    }
}
impl Animations {
    /// Parse a comma-separated animation list.
    pub fn parse(text: &str) -> Result<Self, ParseError> {
        let mut rows = vec![0.; 17 * 9 + 2 * text.len()];
        let mut meta = [0; 9];
        let code = k::motion_animations_parse(
            text.as_bytes(),
            LINKED.load(Ordering::Acquire),
            &mut rows,
            &mut meta,
        )
        .unwrap();
        if code != 0 {
            return Err(error(code, text, "", &meta));
        }
        let mut view = &rows[..meta[8] as usize];
        let mut result = Vec::with_capacity(meta[7] as usize);
        for _ in 0..meta[7] {
            result.push(unpack_rule(text, view));
            view = &view[17 + 2 * view[16] as usize..];
        }
        assert!(view.is_empty());
        Ok(Self(result))
    }
    /// Resolve each requested rule and return the names K dropped.
    pub fn resolve<'k>(
        &mut self,
        mut lookup: impl FnMut(&str) -> Option<&'k Keyframes>,
    ) -> Vec<String> {
        let n = self.0.len() as u32;
        let mut dropped = Vec::new();
        let mut kept = 0;
        let mut i = 0;
        loop {
            let request = k::motion_animations_request(i, n).unwrap();
            if request == u32::MAX {
                break;
            }
            let index = request as usize - dropped.len();
            let answer = lookup(&self.0[index].name);
            let slot = k::motion_animations_resolve(i, kept, answer.is_some()).unwrap();
            if slot.count != 0 {
                self.0[slot.first as usize].keyframes = answer.unwrap().clone();
                kept += 1;
            } else {
                assert_eq!(slot.first as usize, dropped.len());
                dropped.push(self.0.remove(index).name);
            }
            i += 1;
        }
        dropped
    }
    /// CSS spelling with the embedded names.
    pub fn css(&self) -> String {
        self.css_named(&|a| Cow::Borrowed(&a.name))
    }
    /// CSS spelling with names supplied by the caller.
    pub fn css_named(&self, name: &dyn Fn(&Animation) -> Cow<'_, str>) -> String {
        let mut names = String::new();
        let mut index = 0;
        let mut rows = Rows::default();
        let n = self.0.len() as u32;
        loop {
            let i = k::motion_animations_request(index, n).unwrap();
            if i == u32::MAX {
                break;
            }
            let a = &self.0[i as usize];
            let text = name(a);
            push(&mut rows, a, names.len(), text.len());
            names.push_str(&text);
            index += 1;
        }
        write(|dst| k::motion_animations_css_named(&rows.curves, names.as_bytes(), dst).unwrap())
    }
}
fn entries(values: &[f64]) -> Vec<(Property, Value)> {
    values
        .chunks_exact(6)
        .map(|v| (Property::from_slot(v[0] as u32), unpack(&v[1..])))
        .collect()
}
impl Keyframes {
    /// Parse keyframe selectors and declarations.
    pub fn parse(text: &str) -> Result<Self, ParseError> {
        let mut frames = [0.; 160];
        let mut values = vec![0.; 13056];
        let mut curves = vec![0.; 11 + 2 * text.len()];
        let mut meta = [0; 9];
        let code = k::motion_keyframes_parse(
            text.as_bytes(),
            LINKED.load(Ordering::Acquire),
            crate::color::css::links(),
            &mut frames,
            &mut values,
            &mut curves,
            &mut meta,
        )
        .unwrap();
        if code != 0 {
            return Err(error(code, text, "", &meta));
        }
        let mut result = Vec::with_capacity(meta[7] as usize);
        for row in frames[..5 * meta[7] as usize].chunks_exact(5) {
            let at = row[1] as usize;
            let first = row[2] as usize;
            let dark = first + 6 * row[3] as usize;
            result.push(Keyframe {
                offset: row[0],
                easing: (at != 0).then(|| curve(&curves[at - 3..])),
                values: entries(&values[first..dark]),
                dark: entries(&values[dark..dark + 6 * row[4] as usize]),
            });
        }
        Ok(Self(result.into()))
    }
    /// CSS spelling of this rule.
    pub fn css(&self) -> String {
        let r = Rows::new(self, &Easing::Ease);
        write(|dst| k::motion_keyframes_css(&r.frames, &r.values, &r.curves, dst).unwrap())
    }
}
/// CSS spelling of one keyframe value.
pub fn value_css(property: Property, v: Value) -> String {
    write(|dst| k::motion_animation_parse_value_css(property as u32, &v.to_k(), dst).unwrap())
}
/// CSS spelling of a timing function.
pub fn easing_css(e: &Easing) -> String {
    let mut r = Rows::default();
    r.curve(e);
    write(|dst| k::motion_animation_parse_easing_css(&r.curves, dst).unwrap())
}
