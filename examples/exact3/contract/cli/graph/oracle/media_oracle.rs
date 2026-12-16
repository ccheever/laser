#[path = "abi/media.rs"]
#[allow(dead_code)]
mod k;

mod contract_syntax {
    #[derive(Clone)]
    pub struct FontFaceDecl {
        pub source: String,
        pub weight: Option<[u16; 2]>,
        pub italic: bool,
    }
    #[derive(Clone)]
    pub struct FontDecl {
        pub name: String,
        pub faces: Vec<FontFaceDecl>,
        pub id: usize,
    }
    #[derive(Clone)]
    pub struct SoundDecl {
        pub source: String,
        pub id: usize,
    }
}
use contract_syntax::*;
#[derive(Clone, Default)]
struct File {
    fonts: Vec<FontDecl>,
    sounds: Vec<SoundDecl>,
}
fn expected(mut files: Vec<File>) -> Vec<u8> {
    let mut keep = vec![0; files.iter().map(|f| f.fonts.len() + f.sounds.len()).sum()];
    let (fonts, sounds) = include!("media_pin.in");
    for f in fonts {
        keep[f.id] = 1
    }
    for s in sounds {
        keep[s.id] = 1
    }
    keep
}
fn word(buf: &mut Vec<u8>, text: &str) -> k::CliGraphWord {
    let first = buf.len() as u32;
    buf.extend(text.as_bytes());
    k::CliGraphWord {
        first,
        last: buf.len() as u32,
    }
}
fn main() {
    let n: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut seed = 724273u32;
    let mut rand = |m| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as usize % m
    };
    let words = ["", "a", "a", "é", "\n", "a\0", "中", "\u{1f4dd}"];
    let mut seen = 0;
    for i in 0..n {
        let mut files = vec![File::default(); 2];
        let mut bytes = vec![];
        let (mut fonts, mut faces, mut sounds) = (vec![], vec![], vec![]);
        for f in &mut files {
            for _ in 0..rand(4usize) {
                let name = words[rand(8)].to_string();
                let mut ff = vec![];
                let first = faces.len() as u32;
                for _ in 0..rand(4) {
                    let source = words[rand(8)].to_string();
                    let weight = [None, Some([400, 400]), Some([400, 700])][rand(3)];
                    let italic = rand(2) != 0;
                    faces.push(k::CliGraphFace {
                        source: word(&mut bytes, &source),
                        weight: weight.map_or(0, |[lo, hi]| (lo as u32) << 16 | hi as u32),
                        italic: italic as u32,
                    });
                    ff.push(FontFaceDecl {
                        source,
                        weight,
                        italic,
                    });
                }
                f.fonts.push(FontDecl {
                    id: fonts.len(),
                    name: name.clone(),
                    faces: ff,
                });
                fonts.push(k::CliGraphFamily {
                    name: word(&mut bytes, &name),
                    first,
                    count: faces.len() as u32 - first,
                });
            }
        }
        for f in &mut files {
            for _ in 0..rand(4) {
                let source = words[rand(8)].to_string();
                f.sounds.push(SoundDecl {
                    id: fonts.len() + sounds.len(),
                    source: source.clone(),
                });
                sounds.push(word(&mut bytes, &source));
            }
        }
        let mut keep = vec![7; fonts.len() + sounds.len()];
        let result = k::cli_graph_media(&bytes, &fonts, &faces, &sounds, &mut keep);
        assert_eq!(
            result,
            Ok(0),
            "case {i} {bytes:?} {fonts:?} {faces:?} {sounds:?}"
        );
        assert_eq!(
            keep,
            expected(files),
            "case {i} {bytes:?} {fonts:?} {faces:?} {sounds:?}"
        );
        seen += 1;
    }
    println!("{{\"media\":{seen}}}");
}
