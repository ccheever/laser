//! Native-only generator for a web page's `examples/schema.rs` output.
mod page;
use crate::k;
use exact_game_core::{data::Shape, Data, Game, Publication};
use page::{export, reflect, render_page, shape};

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
        check("actions", self.actions.iter().copied())?;
        let mut module = String::new();
        for (slot, (table, rows)) in [
            ("publications", &self.publications),
            ("messagesIn", &self.messages_in),
            ("messagesOut", &self.messages_out),
        ]
        .into_iter()
        .enumerate()
        {
            check(table, rows.iter().map(|row| row.0))?;
            let mut entries = Vec::with_capacity(rows.len());
            for (name, payload) in rows {
                let value = reflect(payload, true).map_err(|status| {
                    let fix = if status == 1 {
                        "use an enum for nested options because both absent cases decode as null"
                    } else {
                        "rename the variant field `name` because it holds the variant discriminator"
                    };
                    format!("{table}: {name:?}; fix: {fix}")
                })?;
                entries.push(format!("{name:?}:{value}"));
            }
            let entries = entries.join(",");
            module.push_str(&export(slot as u32 + 1, &entries, 0));
        }
        module.push_str(&export(4, &shape(&Vec::<crate::HostRecord>::shape()), 0));
        module.push_str(&export(0, &format!("{:?}", self.actions), 0));
        module.push_str(&render::<G>(seed)?);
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

fn check<'a>(table: &str, names: impl Iterator<Item = &'a str>) -> Result<(), String> {
    let slot = match table {
        "actions" => 0,
        "publications" => 1,
        "messagesIn" => 2,
        _ => 3,
    };
    let mut keys = vec![];
    let mut ends = vec![0];
    let mut sorted = vec![];
    for name in names {
        let n = sorted.len() as u32;
        keys.extend(name.as_bytes());
        ends.push(keys.len().try_into().unwrap());
        sorted.push(0);
        let duplicate = k::gw_index(&keys, &ends, &mut sorted, n, n + 1).unwrap() != u32::MAX;
        let code = k::gw_name(slot, name.as_bytes(), duplicate).unwrap();
        return Err(match code {
            0=>continue,
            1=>format!("{table}: {name:?}; fix: remove the leading byte order mark"),
            2=>format!("{table}: name is {} bytes; fix: shorten it to 65506 UTF-8 bytes",name.len()),
            3=>format!("{table}: invalid {name:?}; fix: use a nonempty, printable name other than __proto__"),
            4=>format!("{table}: reserved {name:?}; fix: use a game topic outside the development prefix"),
            _=>format!("{table}: duplicate {name:?}; fix: declare the name once in this table")
        });
    }
    Ok(())
}
