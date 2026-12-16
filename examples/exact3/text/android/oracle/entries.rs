// The two clients use the same inputs. Measure only the selected invocation,
// excluding its setup, its result projection and any subsequent operation.
use exact_layout::{
    BidiLevel, FeatureSetId, FontId, FontStyle, Glyph, Lang, Script, ShapeRequest, Shaper,
};
use std::panic::{AssertUnwindSafe, catch_unwind};

thread_local! {
    static REQUIRED: std::cell::Cell<Option<String>> = const { std::cell::Cell::new(None) };
    static FAILED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
fn observe<T>(name: &str, f: impl FnOnce() -> T) -> T {
    let before = ta_adapter::calls();
    let answer = f();
    let calls = ta_adapter::calls() - before;
    eprintln!("entry {name} {calls}");
    REQUIRED.with(|required| {
        let target = required.take();
        if matches!(target.as_deref(), Some("*")) || target.as_deref() == Some(name) {
            if calls == 0 {
                eprintln!("no K binding returned for {name}");
                FAILED.set(true);
            }
        }
        required.set(target);
    });
    answer
}

macro_rules! client {
    ($mod:ident,$api:ident,$bridge:ident) => {
        mod $mod {
            use super::*;
            use $api::{
                AndroidFonts, AndroidShaper, AndroidShaperBridge, HostShapeRequest, Utf16Map,
            };
            use $bridge::JniAndroidShaperBridge as Jni;

            pub fn boundaries() {
                let mut s = AndroidShaper::new(Failing(false));
                let value = observe("AndroidShaper.word_boundaries", || {
                    s.word_boundaries("ab", Lang(0)).unwrap()
                });
                println!("{:?}", value.boundaries);
            }
            pub fn run() {
                let mut m = observe("Utf16Map.default", Utf16Map::default);
                observe("Utf16Map.fill", || m.fill("é🌍x"));
                println!(
                    "{} {} {}",
                    observe("Utf16Map.unit_len", || m.unit_len()),
                    observe("Utf16Map.byte", || m.byte(2)),
                    observe("Utf16Map.unit", || m.unit(5))
                );
                for i in [u32::MAX as usize, 1usize << 32, usize::MAX] {
                    println!("{} {}", m.unit(i), m.byte(i));
                }
                let mut g = [3, 1, 2].map(|cluster| Glyph {
                    id: 3,
                    advance: 1.,
                    x_offset: 0.,
                    y_offset: 0.,
                    cluster,
                });
                observe("monotone_clusters", || {
                    $api::monotone_clusters(&mut g, false)
                });
                println!(
                    "{g:?} {:?}",
                    observe("decode_packed_run", || $api::decode_packed_run(&[0; 12]))
                );
                let d = observe("AndroidFonts.default", AndroidFonts::default);
                println!("{:?}", d.faces());
                let mut f = observe("AndroidFonts.new", AndroidFonts::new);
                let i = observe("AndroidFonts.intern", || f.intern("regular", 350));
                observe("AndroidFonts.register_custom_stack", || {
                    f.register_custom_stack(8, vec!["family:sans".into()])
                });
                let font = observe("AndroidFonts.resolve_font", || {
                    f.resolve_font(FontId::custom_stack(8, false), 13., 501)
                });
                let key = observe("AndroidFonts.face_key", || f.face_key(FontId(i)));
                println!(
                    "{font:?} {key:?} {:?}",
                    observe("AndroidFonts.faces", || f.faces())
                );
                let tag = observe("AndroidFonts.lang", || f.lang("ja"));
                println!(
                    "{tag:?} {:?}",
                    observe("AndroidFonts.lang_tag", || f.lang_tag(tag))
                );
                observe("AndroidFonts.clear_environment_caches", || {
                    f.clear_environment_caches()
                });

                let (et, vt) = tables();
                let (env, vm) = (&et.as_ptr(), &vt.as_ptr());
                host(|h| {
                    *h = Host {
                        env: env as *const _ as usize,
                        vm: vm as *const _ as usize,
                        wire: vec![0; 12],
                        data: vec![1, 0, 0xffffffff, 2],
                        len: i32::MAX,
                        ..Host::default()
                    }
                });
                let new = || unsafe { Jni::new(vm, env, (H + 3) as Obj, 33).unwrap() };
                let mut b = observe("JniAndroidShaperBridge.new", new);
                println!(
                    "{}",
                    observe("JniAndroidShaperBridge.provider_version", || b
                        .provider_version())
                );
                let req = HostShapeRequest {
                    context: "é",
                    target_utf16_start: 0,
                    target_utf16_len: 1,
                    face_key: "face",
                    size: 15.,
                    weight: 456,
                    rtl: true,
                    lang_tag: "fr",
                };
                println!(
                    "{:?}",
                    observe("JniAndroidShaperBridge.shape_run", || b.shape_run(&req))
                );
                println!(
                    "{:?}",
                    observe("JniAndroidShaperBridge.font_metrics", || b
                        .font_metrics("face", 15., 456))
                );
                println!(
                    "{:?}",
                    observe("JniAndroidShaperBridge.word_boundaries", || b
                        .word_boundaries("é", "fr"))
                );
                observe("JniAndroidShaperBridge.drop", || drop(b));

                let bridge = new();
                let mut s = observe("AndroidShaper.new", || AndroidShaper::new(bridge));
                let q = request();
                let style = style();
                println!("{:?}", observe("AndroidShaper.shape", || s.shape(&q)));
                println!(
                    "{:?}",
                    observe("AndroidShaper.fallback", || s.fallback(
                        "ab",
                        &style,
                        Lang(0)
                    ))
                );
                println!(
                    "{:?}",
                    observe("AndroidShaper.metrics", || s.metrics(q.font))
                );
                println!(
                    "{:?}",
                    observe("AndroidShaper.word_boundaries", || s
                        .word_boundaries("ab", Lang(0)))
                );
                println!(
                    "{:?}",
                    observe("AndroidShaper.capabilities", || s.capabilities())
                );
                observe("AndroidShaper.reset_session_caches", || {
                    s.reset_session_caches()
                });
                drop(s);
                host(|h| println!("{:?}", h.log));
                for which in 0..4 {
                    recover(which)
                }
            }

            struct Failing(bool);
            impl Failing {
                fn check(&mut self) {
                    if std::mem::take(&mut self.0) {
                        panic!("host unwound")
                    }
                }
            }
            impl AndroidShaperBridge for Failing {
                fn shape_run(&mut self, _: &HostShapeRequest<'_>) -> $api::HostShapedRun {
                    self.check();
                    Default::default()
                }
                fn font_metrics(&mut self, _: &str, _: f32, _: u16) -> exact_layout::FontMetrics {
                    self.check();
                    exact_layout::FontMetrics {
                        ascent: 1.,
                        descent: 2.,
                        line_gap: 3.,
                        x_height: 4.,
                        alphabetic_baseline: 5.,
                        ideographic_baseline: 6.,
                        hanging_baseline: 7.,
                    }
                }
                fn word_boundaries(&mut self, _: &str, _: &str) -> Option<Vec<usize>> {
                    self.check();
                    Some(vec![2, 1, 0, 2, 3])
                }
                fn provider_version(&self) -> String {
                    "version".into()
                }
            }
            fn recover(which: u32) {
                let mut s = AndroidShaper::new(Failing(true));
                let q = request();
                let mut call = |s: &mut AndroidShaper<Failing>| match which {
                    0 => format!("{:?}", s.shape(&q)),
                    1 => format!("{:?}", s.fallback("ab", &style(), Lang(0))),
                    2 => format!("{:?}", s.metrics(q.font)),
                    _ => format!("{:?}", s.word_boundaries("ab", Lang(0))),
                };
                let p = catch_unwind(AssertUnwindSafe(|| call(&mut s))).unwrap_err();
                assert_eq!(p.downcast_ref::<&str>(), Some(&"host unwound"));
                println!(
                    "recovered {which} {:?} {:?}",
                    s.fonts.faces(),
                    s.capabilities()
                );
                println!("{}", call(&mut s));
            }
        }
    };
}
fn request() -> ShapeRequest<'static> {
    ShapeRequest {
        paragraph: "ab",
        shared: None,
        target: 0..2,
        context: 0..2,
        font: FontId::generic(1, true),
        level: BidiLevel(0),
        features: FeatureSetId(0),
        script: Script(0),
        lang: Lang(0),
    }
}
fn style() -> FontStyle {
    FontStyle {
        font: FontId::generic(2, true),
        size: 16.,
        weight: 700,
        features: FeatureSetId(0),
    }
}
use ta_adapter::jni as port;
client!(reference, exact_text_android, original);
client!(subject, ta_adapter, port);
fn main() {
    std::panic::set_hook(Box::new(|info| {
        if info.payload().downcast_ref::<&str>() != Some(&"host unwound") {
            eprintln!("{info}")
        }
    }));
    assert_eq!(ta_adapter::checked_len(u32::MAX as usize), u32::MAX);
    if usize::BITS > 32 {
        assert!(catch_unwind(|| ta_adapter::checked_len(1usize << 32)).is_err());
        assert!(catch_unwind(|| ta_adapter::checked_len(usize::MAX)).is_err());
    }
    let mode = std::env::args().nth(1).unwrap();
    match mode.as_str() {
        "boundaries" => {
            REQUIRED.set(Some("*".into()));
            subject::boundaries();
        }
        "stock" => reference::run(),
        "adapter" => {
            REQUIRED.set(Some("*".into()));
            subject::run();
        }
        name => {
            // Discard the K answer, then obtain the answer for the selected
            // operation from stock with the same prefix of session calls.
            subject::run();
            REQUIRED.set(Some(name.into()));
            reference::run();
        }
    }
    if FAILED.get() {
        std::process::exit(42)
    }
}
