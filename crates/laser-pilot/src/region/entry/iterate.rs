//! @ref LLP 0049.017.012.000#a-cut-in-the-instruction-graph
//! A cut names the words that survive reentry. Nothing here grants a
//! permission, checks the source range or assumes the counter decreases.
use super::{Labels, Result, Width, identifier, register};

#[derive(Clone)]
pub struct Iteration {
    pub pc: usize,
    pub index: usize,
    pub remaining: usize,
    pub carries: Vec<(String, Vec<usize>)>,
}

fn word(text: &str) -> Result<usize> {
    let (r, Width::W) = register(text)? else {
        return Err("iterate expects a W register".into());
    };
    Ok(r)
}

impl Iteration {
    pub(super) fn parse(text: &str, labels: &Labels) -> Result<Self> {
        let tokens = text.split_whitespace().collect::<Vec<_>>();
        let ["iterate", label, "index", i, "remaining", n, rest @ ..] = tokens.as_slice() else {
            return Err("expected iterate LABEL index wI remaining wN [carry name=wR,...]".into());
        };
        let pc = *labels
            .get(*label)
            .filter(|&&pc| pc != 0)
            .ok_or("iterate needs a label after entry")?;
        let (index, remaining) = (word(i)?, word(n)?);
        let mut slots = vec![index, remaining];
        if index == remaining {
            return Err("iterate words overlap".into());
        }
        let mut carries = Vec::new();
        if !rest.is_empty() {
            let ["carry", list @ ..] = rest else {
                return Err("expected carry".into());
            };
            for binding in list.join(" ").split(',') {
                let (name, r) = binding.split_once('=').ok_or("expected name=wN")?;
                let name = name.trim();
                // @ref LLP 0049.017.012.000#several-source-steps-per-visit
                // Grouping changes the cut relation, never the allocation.
                if !identifier(name) || carries.iter().any(|(k, _)| k == name) {
                    return Err("invalid or repeated iterate carry or register".into());
                }
                let mut parts = Vec::new();
                for part in r.split("+%") {
                    let reg = word(part.trim())?;
                    if slots.contains(&reg) {
                        return Err("invalid or repeated iterate carry or register".into());
                    }
                    slots.push(reg);
                    parts.push(reg);
                }
                carries.push((name.to_owned(), parts));
            }
        }
        Ok(Self {
            pc,
            index,
            remaining,
            carries,
        })
    }
}

pub(super) struct Indexed {
    pub word: u32,
    pub operands: String,
    pub reads: u64,
    pub writes: u64,
    pub store: Option<usize>,
}

// @ref LLP 0049.017.012.001#substitution — include the offset register
// and stored datum when checking the physical frame of every helper.
pub(super) fn indexed(row: &str) -> Result<Option<Indexed>> {
    let Some((op, args)) = row.split_once(char::is_whitespace) else {
        return Ok(None);
    };
    if !matches!(op, "ldr" | "str") || !args.contains("uxtw") {
        return Ok(None);
    }
    let bad = "expected wD,[xBase,wIndex,uxtw #2]";
    let (d, addr) = args.split_once(',').ok_or(bad)?;
    let d = word(d.trim())?;
    let fields = addr
        .trim()
        .strip_prefix('[')
        .and_then(|a| a.strip_suffix(']'))
        .ok_or(bad)?
        .split(',')
        .map(str::trim)
        .collect::<Vec<_>>();
    let [base, index, "uxtw #2"] = fields.as_slice() else {
        return Err(bad.into());
    };
    let (a, Width::X) = register(base)? else {
        return Err(bad.into());
    };
    let b = word(index)?;
    let load = op == "ldr";
    let fixed = if load { 0xb8605800 } else { 0xb8205800 };
    Ok(Some(Indexed {
        word: fixed | ((b as u32) << 16) | ((a as u32) << 5) | d as u32,
        operands: format!(".indexed {load} {d} {a} {b}"),
        reads: (1 << a) | (1 << b) | if load { 0 } else { 1 << d },
        writes: if load { 1 << d } else { 0 },
        store: (!load).then_some(a),
    }))
}
