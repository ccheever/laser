// Pinned target_lookup with independently controllable catalogue replies.
use exact_core_plan::{
    appkit_command, AdmissionHost, CLIPBOARD_WRITER, HIDDEN_TEXT, HOST_COMMANDS, LISTS, ROOT_FONT,
};
use std::cell::Cell;
include!("abi/admission.rs");

#[derive(Clone, Copy, PartialEq)]
enum StyleColumn {
    Terminal,
}
mod vocab {
    pub enum StyleId {
        Filter = 2,
        CaretColor = 4,
    }
}
#[derive(Clone, Copy)]
struct Property;
impl Property {
    fn scroll_spacing(self) -> bool {
        true
    }
}
#[derive(Clone, Copy)]
enum Lower {
    Metadata,
    Paint(u16),
    Style(Property),
    Original,
}
#[derive(Clone, Copy)]
struct Links {
    property_mask: u32,
    style_column: Option<StyleColumn>,
}
thread_local! {
    static RULE:Cell<u32>=const{Cell::new(0)};
    static SCENE:Cell<bool>=const{Cell::new(false)};
    static STEPS:Cell<u32>=const{Cell::new(0)};
}
fn push(v: u32) {
    STEPS.set(STEPS.get() * 10 + v)
}
impl Links {
    fn admits_pages<const SELECT: u32>(self) -> bool {
        SELECT & self.property_mask & 524288 != 0
    }
}
mod catalog {
    pub const PAGE_TABLES: &[&str] = &["table.resource_pages"];
}
mod support {
    use super::*;
    pub const ROOT_FONT_KEY: &str = "command.setRootFontSize";
    pub const VISIBILITY_KEY: &str = "style.visibility";
    pub fn lookup_for(_: &str, _: bool, _: AdmissionHost) -> Option<Lower> {
        push(1);
        match RULE.get() {
            1 => Some(Lower::Original),
            2 => Some(Lower::Paint(2)),
            3 => Some(Lower::Style(Property)),
            4 => Some(Lower::Paint(4)),
            _ => None,
        }
    }
    pub fn unread_key<const SELECT: u32>(_: u32, _: &str) -> bool {
        push(7);
        false
    }
}
mod native_tables {
    use super::*;
    pub fn uikit_scene(_: AdmissionHost, _: Option<StyleColumn>) -> bool {
        SCENE.get()
    }
}
mod terminal {
    use super::*;
    pub fn lookup(_: &str) -> Option<Lower> {
        push(4);
        None
    }
}
mod lists {
    use super::*;
    pub fn lookup(_: &str) -> Option<Lower> {
        push(5);
        None
    }
}
mod theme {
    use super::*;
    pub fn lookup_extra<const SELECT: u32>(_: Links, _: &str) -> Option<Lower> {
        push(6);
        None
    }
}
include!("target.rs");

fn check<const SELECT: u32>(key: &str, h: u32, flags: u32, rule: u32) -> u32 {
    let host = [
        AdmissionHost::Portable,
        AdmissionHost::UIKit,
        AdmissionHost::AppKit,
        AdmissionHost::AndroidCanvas,
    ][h as usize];
    let scene = h == 1 || h == 0 && flags & 1 != 0;
    let terminal = flags & 2 != 0;
    let mask = if flags & 4 != 0 { u32::MAX } else { 0 };
    let links = Links {
        property_mask: mask,
        style_column: terminal.then_some(StyleColumn::Terminal),
    };
    RULE.set(rule);
    SCENE.set(scene);
    STEPS.set(0);
    let answer = links.target_lookup::<SELECT>(host)(key);
    let expected = STEPS.get() * 10
        + match answer {
            Some(Lower::Metadata) => 3,
            Some(_) => 2,
            None => 0,
        };
    let mut actual = 0;
    let mut last = 0;
    for _ in 0..6 {
        last = ffi::cp_admission_lookup(
            key.as_bytes(),
            h,
            SELECT,
            mask,
            scene,
            true,
            terminal,
            last,
            rule,
        )
        .unwrap();
        actual = actual * 10 + last;
        if matches!(last, 0 | 2 | 3) {
            break;
        }
    }
    assert_eq!(actual, expected, "{key:?} {h} {flags} {rule} {SELECT}");
    expected
}
fn main() {
    let names = include!("lookup_names.rs");
    let mut state = 0x78255u32;
    let mut n = 0;
    for i in 0..1_000_000 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut key = names[(state >> 16) as usize % names.len()].to_owned();
        if i % 5 == 0 {
            key.push(char::from((state >> 8) as u8))
        }
        if i % 5 == 1 {
            key.pop();
        }
        let h = (state >> 5) % 4;
        let flags = (state >> 9) % 8;
        let rule = if i % 2 == 0 { 0 } else { (state >> 12) % 5 };
        if state & 4 != 0 {
            check::<0>(&key, h, flags, rule);
        } else {
            check::<{ u32::MAX }>(&key, h, flags, rule);
        }
        n += 1;
    }
    eprintln!("{n}");
    for key in names {
        for h in 0..4 {
            let mut words = Vec::new();
            for flags in 0..8 {
                for rule in 0..5 {
                    words.push(check::<0>(key, h, flags, rule));
                    words.push(check::<{ u32::MAX }>(key, h, flags, rule));
                }
            }
            println!(
                "{key}\t{h}\t{}",
                words
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(" ")
            );
        }
    }
}
