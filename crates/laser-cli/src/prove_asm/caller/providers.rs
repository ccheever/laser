//! @ref LLP 0049.012.003#revision — provider-local packet and
//! function indices can repeat. Only the graph slot is globally unique.
use super::*;

#[derive(Clone)]
pub(super) struct Binding {
    pub slot: usize,
    pub prefix: String,
    pub tag: String,
    pub packet: Packet,
}

pub(super) type PacketsByFunction = BTreeMap<(usize, u32), Option<Binding>>;

pub(super) fn compose(
    units: &[BoundModule<'_>],
    providers: Vec<Packets>,
) -> Result<(String, PacketsByFunction, String)> {
    if providers.is_empty() {
        return Err("missing machine packets".into());
    }
    let mut names = BTreeSet::new();
    if units.iter().any(|u| !names.insert(&u.module().name)) {
        return Err("ambiguous caller module".into());
    }
    let mut seen = BTreeSet::new();
    let combined = providers.len() > 1;
    let mut script = if combined {
        ProvedAssembly::caller_library()?
    } else {
        String::new()
    };
    let mut table = BTreeMap::new();
    let mut manifest = vec![];
    for provider in providers {
        let (index, m) = units
            .iter()
            .map(BoundModule::module)
            .enumerate()
            .find(|(_, m)| m.name == provider.module)
            .ok_or("unknown packet provider")?;
        if !seen.insert(index) {
            return Err("duplicate packet provider".into());
        }
        let prefix = if combined {
            if provider.reverse {
                return Err("combined caller equations require fixed blocks".into());
            }
            // Compiler-owned range in the in-memory proof. Never scan
            // files or rename terms by replacing substrings.
            let body = provider
                .script
                .get(provider.range)
                .ok_or("incomplete proof declarations")?;
            writeln!(
                script,
                "\nnamespace Laser.Machine.P{index}\n{body}\nend Laser.Machine.P{index}"
            )
            .unwrap();
            format!("P{index}.")
        } else {
            script = provider.script;
            String::new()
        };
        for (local, (name, packet)) in provider.blocks.into_iter().enumerate() {
            let mut matches = m.functions.iter().filter(|f| f.name == name);
            let f = matches.next().ok_or("unresolved selected function")?;
            if matches.next().is_some() {
                return Err("ambiguous selected function".into());
            }
            let slot = manifest.len();
            let id = f.id.0;
            let tag = &provider.tag;
            let selected = packet.map(|packet| Binding {
                slot,
                prefix: prefix.clone(),
                tag: tag.clone(),
                packet,
            });
            if table.insert((index, id), selected).is_some() {
                return Err("duplicate qualified selected function".into());
            }
            manifest.push(format!(
                r#"{{"slot":{slot},"provider":{index},"name":{},"id":{id},"packet":{local},"tag":{}}}"#,
                jstr(&format!("{}.{}",m.name,f.name)),jstr(tag)));
        }
    }
    let bindings = if combined {
        format!(r#""bindings":[{}],"#, manifest.join(","))
    } else {
        String::new()
    };
    Ok((script, table, bindings))
}
