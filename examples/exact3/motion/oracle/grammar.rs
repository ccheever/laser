// Compare both crates in one process. Debug on the original public result
// types preserves round-trip float spellings, signed zero and error detail.
use std::fmt::Write;
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.next() as usize % items.len()]
    }
    fn number(&mut self) -> String {
        let n = self.next() % 10000;
        match self.next() % 12 {
            0 => self
                .pick(&[
                    "", "-0", "0", "+.0", "0.", "NaN", "inf", "--3", "1e-", "1e9999", "4e-324",
                    "1e-400", "1E309", "000.0001",
                ])
                .into(),
            1 => format!("{}e{}", n, self.next() % 640),
            2 => format!("-{}.{:06}e-{}", n, self.next() % 1000000, self.next() % 330),
            3 => format!(".{n}"),
            4 => format!("+{n}"),
            5 => format!("-{n}"),
            _ => format!("{}", self.next() % 341),
        }
    }
    fn damage(&mut self, s: &mut String) {
        if self.next() % 5 == 0 {
            let pos = self.next() as usize % (s.len() + 1);
            if s.is_char_boundary(pos) {
                let c = self.pick(&[
                    "\r\n", "\x00", "\x0c", "\u{7f}", "\u{a0}", "µ", "🪶", "'", "\\", "(", ")",
                    ";", "\t", ",", "%", ":", "/", "{", "}", "\"", "!",
                ]);
                s.insert_str(pos, c);
            }
        }
    }
}
macro_rules! same {
    ($check:expr,$label:expr,$input:expr,$left:expr,$right:expr) => {{
        let c = &mut $check;
        c.a.clear();
        c.b.clear();
        write!(c.a, "{:?}", $left).unwrap();
        write!(c.b, "{:?}", $right).unwrap();
        if c.a != c.b {
            panic!(
                "seed={:#x} case={} parser={} input={:?}\nRust {}\nK {}",
                SEED, c.i, $label, $input, c.a, c.b
            );
        }
        c.count += 1;
    }};
}
struct Check {
    i: u64,
    count: u64,
    a: String,
    b: String,
}
const SEED: u64 = 0x1215_1055_1003;
fn main() {
    let n = std::env::args().nth(1).unwrap().parse::<u64>().unwrap();
    let mut c = Check {
        i: 0,
        count: 0,
        a: String::new(),
        b: String::new(),
    };
    let mut r = Rng(SEED);
    stock::color::css::link_wide();
    ported::color::css::link_wide();
    stock::link_animations();
    ported::link_animations();
    for i in 0..n {
        c.i = i;
        let a = r.number();
        let b = r.number();
        let h = r.number();
        let unit = r.pick(&["", "s", "MS", "ms", "S", "s ", "px", "%", "deg"]);
        let gap = r.pick(&[" ", " ", "\t", "\n", "\r\n", "\u{2003}", "", "  "]);
        let kw = r.pick(&[
            "ease",
            "linear",
            "step-start",
            "infinite",
            "both",
            "ease-In",
            "paused",
            "reverse",
            "none",
            "normal",
            "AUTO",
            "running",
            "alternate-reverse",
            "initial",
            "a-b",
            "exact",
            "'b'",
            "\"foo\"",
        ]);
        let prop = r.pick(&[
            "opacity",
            "translate",
            "scale",
            "height",
            "rotate",
            "all",
            "stroke-dashoffset",
            "layout",
            "fill",
            "background-color",
            "color",
            "d",
            "none",
            "font-weight",
            "--exact-tint",
            "Opacity",
            "bad",
        ]);
        let easing = match r.next() % 7 {
            0 => format!("steps({a},{}end)", gap),
            1 => format!("cubic-bezier({a}, 0, 1,{b})"),
            2 => format!("linear(0, {a} {b}%,1)"),
            3 => format!("spring({a},{b},{h})"),
            _ => kw.to_string(),
        };
        let mut token = match i % 8 {
            0 => format!("{a}{unit}"),
            1 => prop.into(),
            2 => kw.into(),
            3 => easing.clone(),
            4 => format!("{a}s"),
            5 => format!("{b}MS"),
            6 => format!("v{a}_{b}"),
            _ => a.clone(),
        };
        r.damage(&mut token);
        let word = token.as_str();
        let keys = ["ease", "linear", "opacity", "both", "normal", "auto"];
        same!(
            c,
            "is_number",
            word,
            stock::word::is_number(word),
            ported::word::is_number(word)
        );
        same!(
            c,
            "number",
            word,
            stock::word::number(word),
            ported::word::number(word)
        );
        same!(
            c,
            "time",
            word,
            stock::word::time(word),
            ported::word::time(word)
        );
        same!(
            c,
            "time_like",
            word,
            stock::word::time_like(word),
            ported::word::time_like(word)
        );
        same!(
            c,
            "strip_unit",
            (word, unit),
            stock::word::strip_unit(word, unit),
            ported::word::strip_unit(word, unit)
        );
        same!(
            c,
            "keyword",
            word,
            stock::word::keyword(word, &keys),
            ported::word::keyword(word, &keys)
        );
        same!(
            c,
            "easing_call",
            word,
            stock::word::easing_call(word),
            ported::word::easing_call(word)
        );
        same!(
            c,
            "is_easing",
            word,
            stock::word::is_easing(word),
            ported::word::is_easing(word)
        );
        same!(
            c,
            "animation::is_easing",
            word,
            stock::animation::is_easing(word),
            ported::animation::is_easing(word)
        );
        same!(
            c,
            "property",
            word,
            stock::Property::from_name(word),
            ported::Property::from_name(word)
        );
        same!(
            c,
            "author",
            word,
            stock::Property::from_author_name(word),
            ported::Property::from_author_name(word)
        );
        same!(
            c,
            "transition property",
            word,
            stock::TransitionProperty::from_name(word),
            ported::TransitionProperty::from_name(word)
        );
        let mut left = stock::animation::Slots::default();
        let mut right = ported::animation::Slots::default();
        same!(
            c,
            "slots",
            (word, kw),
            (left.take(word), left.take(kw), left),
            (right.take(word), right.take(kw), right)
        );
        let key = stock::animation::LONGHANDS[i as usize % 8];
        let mut left = stock::Animation::default();
        let mut right = ported::Animation::default();
        same!(
            c,
            "longhand",
            (key, word),
            (left.set_longhand(key, word), left),
            (right.set_longhand(key, word), right)
        );
        let mut paint = match r.next() % 12 {
            0 => format!("#{:06x}", r.next() & 0xffffff),
            1 => format!("rgb({a},{gap}{b},{h})"),
            2 => format!("RGB({a}% {b}% {h}% / .5)"),
            3 => format!("rgba({a},10,30,{b})"),
            4 => format!("hsl({a}deg {b}% {h}%)"),
            5 => format!("oklab(.3 {a} {b} / .6)"),
            6 => format!("oklch({a}% 0.1 {b})"),
            7 => format!("color(display-p3 {a} .3 {h})"),
            8 => format!("hwb({a} {b}% 20%)"),
            9 => format!("lab({a}% 1 0)"),
            _ => r
                .pick(&[
                    "red",
                    "transparent",
                    "CurrentColor",
                    "#abcd",
                    "white",
                    "blue",
                    "aqua",
                    "",
                ])
                .into(),
        };
        r.damage(&mut paint);
        same!(
            c,
            "color",
            paint,
            stock::color::parse(&paint),
            ported::color::parse(&paint)
        );
        same!(
            c,
            "css",
            paint,
            stock::color::css::parse(&paint),
            ported::color::css::parse(&paint)
        );
        same!(
            c,
            "exact css",
            paint,
            stock::color::css::parse_exact(&paint),
            ported::color::css::parse_exact(&paint)
        );
        let tail = r.pick(&["", "", "", ",none", ",scale 1s ease", ",", ", -1s z"]);
        let mut tr = format!("{prop}{gap}{a}{unit} {easing}{tail}");
        let mut anim = format!("name{} {b}ms{gap}{easing} {word}{tail}", i % 31);
        let mut frames = match r.next() % 5 {
            0 => format!("from{{opacity:{a}}}to{{opacity:{b}}}"),
            1 => format!("0%,{a}%{{color:{paint};}}100%{{opacity:.3}}"),
            2 => format!("{a}%{{{prop}:{word};animation-timing-function:{easing};}}"),
            3 => format!("to {{translate: {a}px {b}px;scale:{h}}}"),
            _ => format!("from {{ {prop}: {a}{unit}; }} to {{ {prop}: {b}{unit} }}"),
        };
        let mut gesture = match r.next() % 10 {
            0 => format!("tap;pan;simultaneous(0,{a})"),
            1 => format!("swipe(both, knee={a}, resistance=0.2, commit={b})"),
            2 => format!("height-drag(min=0,max={a},detents=20 {b})"),
            3 => format!("photo-transform(min-scale=.5, max-scale={a})"),
            4 => format!("detents(translate, -{a}, 0, {b}, resistance=0.2)"),
            5 => format!("long-press(duration={a}); pan; sequence(0,1)"),
            6 => format!("tap;tap;require-failure({a},{b})"),
            7 => format!("pan(axes=x,min-distance={a})"),
            8 => format!("tap({word})"),
            _ => r
                .pick(&[
                    "pan",
                    "tap",
                    "",
                    "rotate",
                    "pinch",
                    "long-press",
                    "pan;tap;exclusive(1,0)",
                ])
                .into(),
        };
        match i % 8192 {
            0..=2 => {
                tr = vec!["opacity 1s"; 7 + (i % 8192) as usize].join(",");
                anim = vec!["a 1s"; 7 + (i % 8192) as usize].join(",");
            }
            3..=5 => {
                frames = (0..28 + (i % 8192))
                    .map(|j| format!("{j}%{{opacity:.5}}"))
                    .collect();
            }
            6..=8 => {
                gesture = vec!["pan"; 249 + (i % 8192) as usize].join(";");
            }
            _ => {}
        }
        for s in [&mut tr, &mut anim, &mut frames, &mut gesture] {
            r.damage(s);
        }
        same!(
            c,
            "transition",
            tr,
            stock::Transitions::parse(&tr),
            ported::Transitions::parse(&tr)
        );
        same!(
            c,
            "animation",
            anim,
            stock::Animations::parse(&anim),
            ported::Animations::parse(&anim)
        );
        same!(
            c,
            "keyframes",
            frames,
            stock::Keyframes::parse(&frames),
            ported::Keyframes::parse(&frames)
        );
        same!(
            c,
            "gesture",
            gesture,
            stock::gesture::parse_gesture_dsl(&gesture),
            ported::gesture::parse_gesture_dsl(&gesture)
        );
    }
    println!("{} {} {}", SEED, n, c.count);
}
