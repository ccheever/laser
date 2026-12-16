use std::collections::{BTreeMap, BTreeSet};

type Names = (BTreeSet<String>, BTreeSet<String>);
type Modules = (BTreeMap<String, String>, String);

impl Free {
    fn resolve(&self, op: u32, ends: &mut [u32]) -> Result<String, String> {
        let mut dst = vec![0; self.store.len().max(512)];
        loop {
            let code = chunks::web_chunks_resolve(
                op,
                &self.store,
                self.rows.as_flattened(),
                &mut dst,
                ends,
            )
            .unwrap();
            match code {
                -1 => dst.resize(
                    next_capacity(dst.len()).ok_or("chunk result exceeds the u32 ABI")?,
                    0,
                ),
                -3 | -2 => return Err("invalid Oxc transport".into()),
                ..=-4 => {
                    dst.truncate((-4 - code) as usize);
                    return Err(String::from_utf8(dst).unwrap());
                }
                n => {
                    dst.truncate(n as usize);
                    return Ok(String::from_utf8(dst).unwrap());
                }
            }
        }
    }

    fn names(&self) -> Result<Names, String> {
        let text = self.resolve(0, &mut [])?;
        let (bound, written) = text.split_once('|').ok_or("missing session result")?;
        Ok((identifiers(bound).collect(), identifiers(written).collect()))
    }

    fn modules(&self, templates: &BTreeMap<String, String>) -> Result<Modules, String> {
        let mut ends = vec![0; templates.len() + 1];
        let text = self.resolve(1, &mut ends)?;
        if ends[0] as usize != templates.len() || *ends.last().unwrap() as usize > text.len() {
            return Err("missing template result".into());
        }
        let mut at = 0;
        let mut output = BTreeMap::new();
        for (key, &end) in templates.keys().zip(&ends[1..]) {
            output.insert(key.clone(), text[at..end as usize].into());
            at = end as usize;
        }
        Ok((output, text[at..].into()))
    }
}

fn identifiers(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split_terminator(',').map(str::to_owned)
}

pub fn session_names(session: &str) -> Result<Names, String> {
    let mut input = Free::default();
    input.module(session);
    input.names()
}

pub fn missing_session_helpers(
    module_source: &str,
    required: &[&str],
) -> Result<Vec<String>, String> {
    let mut input = Free::default();
    input.module(module_source);
    input.helpers(required);
    Ok(identifiers(&input.resolve(2, &mut [])?).collect())
}

pub fn close_templates(
    templates: &BTreeMap<String, String>,
    session: &str,
) -> Result<Modules, String> {
    let mut input = Free::default();
    input.module(session);
    for text in templates.values() {
        input.module(text);
    }
    input.modules(templates)
}

// The original tests inject a counting FnMut at the module boundary.
// Only that test seam needs the bound set before collecting the batch.
#[cfg(test)]
pub(super) fn analyse(text: &str, _: &BTreeSet<String>) -> Result<Free, String> {
    let mut input = Free::default();
    input.module(text);
    Ok(input)
}

#[cfg(test)]
pub(super) fn close_with(
    templates: &BTreeMap<String, String>,
    session: &str,
    mut analyse: impl FnMut(&str, &BTreeSet<String>) -> Result<Free, String>,
) -> Result<Modules, String> {
    let mut input = Free::default();
    input.module(session);
    let (bound, _) = input.names()?;
    for text in templates.values() {
        let mut next = analyse(text, &bound)?;
        for row in &mut next.rows {
            row[1] += u32::try_from(input.store.len()).unwrap();
        }
        input.rows.append(&mut next.rows);
        input.store.append(&mut next.store);
    }
    input.modules(templates)
}
