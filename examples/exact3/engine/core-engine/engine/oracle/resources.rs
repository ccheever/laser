#![allow(dead_code)]
extern crate alloc;
use std::cell::Cell;

struct Row { keep: bool, transient: bool, each: Span, source: usize }
struct Span { len: u32 }
struct Resources { fields: Vec<u8>, trace: Cell<u32> }
impl Resources {
    fn note(&self, n: u32) { self.trace.set(self.trace.get() * 10 + n); }
    fn len(&self) -> usize { self.note(1); self.fields.len() }
    fn get(&self, i: usize) -> Option<Row> {
        self.note(2 + i as u32);
        let flags = self.fields.get(i)?;
        Some(Row {
            keep: flags & 1 != 0,
            transient: flags & 2 != 0,
            each: Span { len: if flags & 8 == 0 { 0 } else { u32::MAX } },
            source: i,
        })
    }
}
struct Plan { resources: Resources }
impl Plan {
    fn str(&self, source: usize) -> &str {
        self.resources.note(4 + source as u32);
        ["first", "second"][source]
    }
    fn fetch_named(&self, name: &str) -> Option<()> {
        let i = usize::from(name == "second");
        (self.resources.fields[i] & 4 != 0).then_some(())
    }
}
mod exact_core_plan {
    pub mod kept {
        use super::super::Plan;
        // PINNED_PREDICATES
        pub struct KeptImage(pub u32);
        impl KeptImage {
            pub fn decode(p: &Plan, image: &[u8]) -> Option<Self> {
                p.resources.note(6);
                (image[0] != 1).then_some(Self(u32::from(image[0])))
            }
            pub fn decode_for_account(p: &Plan, image: &[u8], key: Option<&str>) -> Option<Self> {
                assert_eq!(key, Some("key"));
                Self::decode(p, image)
            }
            pub fn for_account(key: String) -> Self {
                assert_eq!(key, "key");
                Self(4)
            }
        }
    }
}
use exact_core_plan::kept::KeptImage;
// Keep the same observable decoder peer on both sides of this
// scheduler probe. The typed image probe exercises the real decoder.
mod ce_image {
    use super::*;
    pub fn decode(p: &Plan, image: &[u8], account: Option<&str>) -> Option<KeptImage> {
        match account {
            Some(_) => KeptImage::decode_for_account(p, image, account),
            None => KeptImage::decode(p, image),
        }
    }
}
struct KeptStore { image: KeptImage, dirty: bool, conditional: std::collections::BTreeMap<u32,u32> }
enum Reason { Table }
struct Refusal { reason: Reason, detail: String, fix: &'static str }
struct Probe<const DATA: bool> {
    plan: Plan,
    kept: Option<Box<KeptStore>>,
    session: Option<()>,
}
impl<const DATA: bool> Probe<DATA> {
    fn open_with_seed(&mut self, url: &str, seed: Option<&KeptImage>) -> Result<String, Refusal> {
        self.plan.resources.note(if seed.is_some() {7} else {8});
        if seed.is_some_and(|s| s.0 == 3) {
            return Err(Refusal { reason: Reason::Table, detail: "retry".into(), fix: "" });
        }
        Ok(url.into())
    }
    // PINNED_METHODS
}

fn cases<const D: bool>() {
    for profile in 0u8..20 {
        for account in [None, Some(""), Some("key")] {
            for opened in [false, true] {
                for image in 0u8..4 {
                    let fields = match profile {
                        16 => vec![],
                        17 => vec![1,5],
                        18 => vec![5,5],
                        19 => vec![13,1],
                        n => vec![n],
                    };
                    let mut e = Probe::<D> {
                        plan: Plan { resources: Resources { fields, trace: Cell::new(0) } },
                        kept: None, session: opened.then_some(()),
                    };
                    let bytes = [image];
                    let loan = if image == 0 { &[][..] } else { &bytes[..] };
                    let result = if let Some(key) = account {
                        e.open_kept_for_account("/", key, loan)
                    } else { e.open_kept("/", loan) };
                    match result {
                        Err(e) => {
                            assert!(opened);
                            assert_eq!((e.detail.as_str(), e.fix), ("session is already open", "call open"));
                        }
                        Ok(url) => { assert!(!opened); assert_eq!(url, "/"); }
                    }
                    let flags = u8::from(D) | (u8::from(account.is_some()) << 1)
                        | (u8::from(account == Some("key")) << 2) | (u8::from(opened) << 3);
                    let store = e.kept.map_or(0, |k| { assert!(!k.dirty); k.image.0 });
                    println!("[{profile},{flags},{image},{store},{}]", e.plan.resources.trace.get());
                }
            }
        }
    }
}
fn main() { cases::<false>(); cases::<true>(); }
