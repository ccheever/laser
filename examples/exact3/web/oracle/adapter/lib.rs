//! Rust surface over the K writer. No publishing or escaping policy lives here.
mod k {
    include!(env!("BINDINGS"));
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HistoryMode {
    Document,
    Memory,
    Hash,
}

impl From<u32> for HistoryMode {
    fn from(value: u32) -> Self {
        match value {
            0 => Self::Document,
            1 => Self::Memory,
            2 => Self::Hash,
            _ => panic!("invalid history tag from K"),
        }
    }
}

impl Default for HistoryMode {
    fn default() -> Self {
        k::web_history_default().unwrap().into()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmbedBuild {
    pub history: HistoryMode,
    pub custom_element: Option<String>,
}

impl Default for EmbedBuild {
    fn default() -> Self {
        let options = k::web_embed_defaults().unwrap();
        assert_eq!(options >> 32, 0);
        Self {
            history: (options as u32).into(),
            custom_element: None,
        }
    }
}

fn loan(kind: u32, text: &str, hash: &str) -> Vec<u8> {
    let n = k::web_embed_reserve(
        kind,
        text.len().try_into().unwrap(),
        hash.len().try_into().unwrap(),
    )
    .unwrap();
    vec![0; n as usize]
}

fn finish(mut dst: Vec<u8>, size: i64) -> String {
    let count = usize::try_from(size).expect("K writer refused its own reservation");
    assert!(count <= dst.len());
    dst.truncate(count);
    String::from_utf8(dst).unwrap()
}

pub fn embed_adapter(mode: HistoryMode, initial_url: &str) -> String {
    let mut dst = loan(mode as u32, initial_url, "");
    let n = k::web_embed_adapter(mode as u32, initial_url.as_bytes(), &mut dst).unwrap();
    finish(dst, n)
}

pub fn shadow_css(css: &str) -> String {
    let mut dst = loan(3, css, "");
    let n = k::web_shadow_css(css.as_bytes(), &mut dst).unwrap();
    finish(dst, n)
}

pub fn light_scope_css(app_hash: &str, css: &str) -> String {
    let mut dst = loan(4, css, app_hash);
    let n = k::web_light_scope_css(app_hash.as_bytes(), css.as_bytes(), &mut dst).unwrap();
    finish(dst, n)
}
