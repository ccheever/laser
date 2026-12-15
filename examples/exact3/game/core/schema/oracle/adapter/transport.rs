// The same descriptor transport is used by the stock oracle and the adapter.
#[derive(Default)]
pub struct WireLists {
    pub words: Vec<u64>,
    pub text: Vec<u8>,
    pub names: Vec<&'static str>,
}

impl WireLists {
    pub fn push(&mut self, tag: u64, id: u64, name: &'static str) {
        self.words
            .extend([tag, id, self.text.len() as u64, name.len() as u64]);
        self.text.extend_from_slice(name.as_bytes());
        self.names.push(name);
    }

    pub fn lists(lists: &[&'static List]) -> Self {
        let n: usize = lists
            .iter()
            .map(|l| {
                1 + l.columns.len()
                    + l.resources.len()
                    + l.looks.len()
                    + l.cues.len()
                    + l.columns.iter().map(|c| c.reads.len()).sum::<usize>()
            })
            .sum();
        let mut wire = Self {
            words: Vec::with_capacity((n + 4) * 4),
            text: Vec::with_capacity(n * 32),
            names: Vec::with_capacity(n + 4),
        };
        for list in lists {
            wire.push(
                if list.deadlines.is_some() { 7 } else { 0 },
                list.id.0,
                list.name,
            );
            for c in list.columns {
                wire.push(if c.class == Class::Derived { 2 } else { 1 }, c.id, c.name);
                for id in c.reads {
                    wire.push(5, *id, "");
                }
            }
            for r in list.resources {
                wire.push(3, r.id, r.name);
            }
            for l in list.looks {
                wire.push(4, l.id, l.name);
            }
            for c in list.cues {
                wire.push(6, c.id, c.name);
            }
        }
        wire
    }
}
