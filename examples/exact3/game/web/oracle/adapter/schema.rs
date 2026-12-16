//! Native-only generator for a web page's `examples/schema.rs` output.
mod page;
use crate::k;
use exact_game_core::{data::Shape, Data, Game, Publication};
use page::{expanded, export, extent, part, reflect, render_page, shape, TOO_LARGE};

/// Renders the JavaScript schema module expected by `game/web/build.mjs`:
/// `developmentCommands`, `input`, `argumentsShape`, `tickRate`, `seed`, and `names`.
pub fn render<G: Game>(seed: u64) -> Result<String, String> {
    render_page::<G>(seed, G::Args::shape(), false)
}

/// Prints the page schema module to stdout, panicking on any id collision.
pub fn print<G: Game>(seed: u64) {
    println!(
        "{}",
        render::<G>(seed).unwrap_or_else(|refused| panic!("{refused}"))
    );
}

type Rows = Vec<(&'static str, Shape)>;

/// A page using `export_bridge!`. Each table has its own namespace.
#[derive(Default)]
#[must_use]
pub struct Bridge<'a> {
    actions: &'a [&'a str],
    publications: Rows,
    messages_in: Rows,
    messages_out: Rows,
}

impl<'a> Bridge<'a> {
    /// Actions the page can press and release. Pass `&[]` for none.
    pub fn new(actions: &'a [&'a str]) -> Self {
        Self {
            actions,
            ..Self::default()
        }
    }

    /// A value the game presents with `Publish::new`.
    pub fn publication<T: Data>(mut self, value: Publication<T>) -> Self {
        self.publications.push(value.shape());
        self
    }

    /// A message sent by the page to the game.
    pub fn message_in<T: Data>(mut self, topic: Publication<T>) -> Self {
        self.messages_in.push(topic.shape());
        self
    }

    /// An event the page receives through `export_messages!`.
    pub fn message_out<T: Data>(mut self, topic: Publication<T>) -> Self {
        self.messages_out.push(topic.shape());
        self
    }

    /// Render the complete module. The build splits off the final `names` export.
    pub fn render<G: Game>(&self, seed: u64) -> Result<String, String> {
        let mut module = String::new();
        let mut entries = String::new();
        let rows = [&self.publications, &self.messages_in, &self.messages_out];
        for step in 0.. {
            let req = k::gw_table(step).unwrap();
            let slot = req >> 8;
            match req & 255 {
                0 => break,
                1 if slot == 0 => check(slot, self.actions.iter().copied())?,
                1 => check(slot, rows[slot as usize - 1].iter().map(|r| r.0))?,
                2 => {
                    entries.clear();
                    for (name, payload) in rows[slot as usize - 1] {
                        let value = reflect(payload, true).map_err(|status| {
                            if status == 8 {
                                TOO_LARGE.to_owned()
                            } else {
                                reason(k::gw_payload_reason(status).unwrap(), slot, name)
                            }
                        })?;
                        entries.push_str(&part(5, entries.is_empty(), name, &value)?);
                    }
                }
                3 => module.push_str(&export(slot, &entries, 0)?),
                4 => module.push_str(&export(
                    slot,
                    &shape(&Vec::<crate::HostRecord>::shape())?,
                    0,
                )?),
                5 => {
                    let mut list = part(1, true, "", "")?;
                    for (i, key) in self.actions.iter().enumerate() {
                        list.push_str(&part(2, i == 0, key, "")?);
                    }
                    list.push_str(&part(3, true, "", "")?);
                    module.push_str(&export(slot, &list, 0)?);
                }
                6 => module.push_str(&render::<G>(seed)?),
                _ => unreachable!(),
            }
        }
        Ok(module)
    }

    /// Print only after all declarations and sidecar ids have passed validation.
    pub fn print<G: Game>(&self, seed: u64) {
        println!(
            "{}",
            self.render::<G>(seed)
                .unwrap_or_else(|refused| panic!("{refused}"))
        );
    }
}

fn check<'a>(slot: u32, names: impl Iterator<Item = &'a str>) -> Result<(), String> {
    let names: Vec<_> = names.collect();
    if names.iter().fold(0usize, |n, v| n.saturating_add(v.len())) > crate::wide::BLOCK {
        let mut sorted = Vec::new();
        for &name in &names {
            let seen = crate::wide::insert(&mut sorted, name, |i| names[i]).is_some();
            let mut state = [0; 2];
            let mut offset = 0;
            for piece in crate::wide::chunks(name).chain((name.is_empty()).then_some("")) {
                let code = k::gw_segment(
                    slot,
                    name.len() as u64,
                    offset == 0,
                    offset + piece.len() == name.len(),
                    seen,
                    piece.as_bytes(),
                    &mut state,
                )
                .unwrap();
                if code != 0 {
                    return Err(reason(code, slot, name));
                }
                offset += piece.len();
            }
        }
        return Ok(());
    }
    let mut keys = vec![];
    let mut ends = vec![0];
    for name in names {
        extent(ends.len(), 1)?;
        let end = extent(keys.len(), name.len())?;
        keys.extend(name.as_bytes());
        ends.push(end);
    }
    let status = k::gw_validate(slot, &keys, &ends, &mut vec![0; ends.len() - 1]).unwrap();
    if status == 0 {
        return Ok(());
    }
    let i = (status >> 32) as usize;
    let name = std::str::from_utf8(&keys[ends[i] as usize..ends[i + 1] as usize]).unwrap();
    Err(reason(status as u32, slot, name))
}
fn reason(code: u32, slot: u32, name: &str) -> String {
    let mut text = [0; 12];
    let len = k::gw_namespace(&mut text, slot).unwrap();
    let table = std::str::from_utf8(&text[..len as usize]).unwrap();
    let mut dst = [0; 192];
    let n = k::gw_reason(&mut dst, code, table.as_bytes(), b"@", name.len() as u64).unwrap();
    if code == 2 {
        return String::from_utf8(dst[..n as usize].to_vec()).unwrap();
    }
    let label = part(0, true, name, "").unwrap();
    expanded(&dst[..n as usize], &[(&label, 0)])
}
