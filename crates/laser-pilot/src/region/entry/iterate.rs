//! @ref LLP 0049.017.012.000#a-cut-in-the-instruction-graph
//! A cut names the words that survive reentry. Nothing here grants a
//! permission, checks the source range or assumes the counter decreases.
use super::{Labels, Result, Width, identifier, register};

#[derive(Clone)]
pub struct Iteration {
    pub pc: usize,
    pub range: Option<usize>,
    pub index: usize,
    pub remaining: usize,
    pub bias: u32,
    pub interval: Option<(u32, u32)>,
    pub carries: Vec<(String, Vec<usize>)>,
    pub keep: Vec<(usize, Option<usize>, u32)>,
}

fn word(text: &str) -> Result<usize> {
    let (r, Width::W) = register(text)? else {
        return Err("iterate expects a W register".into());
    };
    Ok(r)
}

// @ref LLP 0049.017.012.000#four-word-registers-at-the-cut
fn parts(text: &str, slots: &mut Vec<usize>, cursor: bool) -> Result<Vec<usize>> {
    let regs = if cursor && text.starts_with('v') && text.contains(".s[") {
        let (v, j) = super::quad::element(text)?;
        vec![super::quad::lanes(v).start + j]
    } else if text.starts_with('v') {
        super::quad::lanes(super::quad::vector(text)?).collect()
    } else {
        vec![word(text)?]
    };
    for &r in &regs {
        if slots.contains(&r) {
            return Err("invalid or repeated iterate carry or register".into());
        }
        slots.push(r);
    }
    Ok(regs)
}

fn offsets(src: &str, count: usize) -> Result<(bool, Vec<u32>)> {
    let (relative, src) = if src == "index" {
        (true, "0")
    } else if let Some(k) = src.strip_prefix("index+") {
        (true, k)
    } else {
        (false, src)
    };
    let parse = |s: &str| {
        s.parse::<u32>()
            .ok()
            .filter(|n| n.to_string() == s)
            .ok_or_else(|| "expected unsigned keep offset".to_string())
    };
    let words = if let Some(list) = src.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
        let values = list.split(',').map(parse).collect::<Result<Vec<_>>>()?;
        if values.len() != count {
            return Err("wrong number of keep offsets".into());
        }
        values
    } else {
        vec![parse(src)?; count]
    };
    Ok((relative, words))
}

// @ref LLP 0049.017.012.000#independently-checked-labels
// Convert a half-open count interval once, without wrapping the upper endpoint.
fn interval(text: &str) -> Result<(u32, u32)> {
    let invalid = "expected nonempty remaining interval in LO..<HI or LO..";
    let number = |s: &str| -> Result<u64> {
        let n = s.parse::<u64>().map_err(|_| invalid)?;
        if n.to_string() != s {
            return Err(invalid.into());
        }
        Ok(n)
    };
    let (lo, hi) = text.split_once("..").ok_or(invalid)?;
    let lo = number(lo)?;
    let hi = if hi.is_empty() {
        1u64 << 32
    } else {
        number(hi.strip_prefix('<').ok_or(invalid)?)?
    };
    if lo >= hi || hi > 1u64 << 32 {
        return Err(invalid.into());
    }
    Ok((lo as u32, (hi - 1) as u32))
}

impl Iteration {
    pub(super) fn parse(text: &str, labels: &Labels) -> Result<Self> {
        Self::read(text, labels, false)
    }

    // @ref LLP 0049.017.013.006#an-authored-group
    // Slot 16 denotes the logical index only. It is not a W register.
    pub(super) fn cursor(text: &str, labels: &Labels) -> Result<Self> {
        Self::read(text, labels, true)
    }

    fn read(text: &str, labels: &Labels, cursor: bool) -> Result<Self> {
        let tokens = text.split_whitespace().collect::<Vec<_>>();
        let ["iterate", label, terms @ ..] = tokens.as_slice() else {
            return Err("expected iterate LABEL [range N] index wI remaining wN".into());
        };
        // @ref LLP 0049.017.012.002#consecutive-ranges-in-one-entry
        let (range, terms) = match terms {
            ["range", n, rest @ ..] => {
                let number = n
                    .parse::<usize>()
                    .ok()
                    .filter(|j| *j > 0 && *j <= 256 && j.to_string() == *n)
                    .ok_or("expected range number from 1 to 256")?;
                (Some(number), rest)
            }
            _ => (None, terms),
        };
        let ["index", i, "remaining", n, rest @ ..] = terms else {
            return Err("expected iterate LABEL index wI remaining wN [carry name=wR,...]".into());
        };
        let pc = *labels
            .get(*label)
            .filter(|&&pc| pc != 0)
            .ok_or("iterate needs a label after entry")?;
        // @ref LLP 0049.017.013.015#counter-representation
        // The annotated sum is the logical count. No add is emitted.
        let (reg, bias) = match n.split_once('+') {
            Some((reg, k)) if cursor => {
                let k = k
                    .parse::<u32>()
                    .ok()
                    .filter(|v| *v != 0 && v.to_string() == k)
                    .ok_or("expected positive remaining bias")?;
                (reg, k)
            }
            Some(_) => return Err("a remaining bias requires a cursor group".into()),
            None => (*n, 0),
        };
        let (index, remaining) = (if cursor { 16 } else { word(i)? }, word(reg)?);
        let mut slots = vec![index, remaining];
        if index == remaining {
            return Err("iterate words overlap".into());
        }
        let (interval, rest) = match rest {
            ["in", text, tail @ ..] => (Some(interval(text)?), tail),
            _ => (None, rest),
        };
        if bias > interval.map_or(0, |(lo, _)| lo) {
            return Err("remaining bias exceeds the lower bound".into());
        }
        let mut keep = Vec::new();
        let rest = if let Some(j) = rest.iter().position(|&x| x == "keep") {
            if j + 1 == rest.len() {
                return Err("empty keep declaration".into());
            }
            for item in &rest[j + 1..] {
                let (lhs, rhs) = item
                    .split_once('=')
                    .ok_or("expected register=expression after keep")?;
                let regs = parts(lhs, &mut slots, cursor)?;
                // @ref LLP 0049.017.012.002#independent-edits-under-a-single-loan
                let (base, values) = if rhs.starts_with('w') {
                    (Some(word(rhs)?), vec![0; regs.len()])
                } else if rhs.starts_with('v') {
                    if !cursor {
                        return Err("keep lane sources require a cursor group".into());
                    }
                    // @ref LLP 0049.017.013.014#repeated-words
                    // Like a W source this must resolve to a carried slot
                    // when the primary local order is known.
                    let (v, j) = super::quad::element(rhs)?;
                    (Some(super::quad::lanes(v).start + j), vec![0; regs.len()])
                } else {
                    let (relative, values) = offsets(rhs, regs.len())?;
                    (relative.then_some(index), values)
                };
                keep.extend(regs.into_iter().zip(values).map(|(r, k)| (r, base, k)));
            }
            &rest[..j]
        } else {
            rest
        };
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
                let mut group = Vec::new();
                for part in r.split("+%") {
                    group.extend(parts(part.trim(), &mut slots, cursor)?);
                }
                carries.push((name.to_owned(), group));
            }
        }
        Ok(Self {
            pc,
            range,
            index,
            remaining,
            bias,
            interval,
            carries,
            keep,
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

#[cfg(test)]
mod tests {
    use super::{super::Entry, interval};

    #[test]
    fn endpoints() {
        assert_eq!(interval("4294967295..").unwrap(), (u32::MAX, u32::MAX));
        assert_eq!(interval("0..<4294967296").unwrap(), (0, u32::MAX));
        assert_eq!(interval("0..<1").unwrap(), (0, 0));
        for invalid in [
            "0..<0",
            "1..<0",
            "0..1",
            "2..<-1",
            "4294967296..",
            "1..<4294967297",
            "+0..",
            "01..",
        ] {
            assert!(interval(invalid).is_err(), "{invalid}");
        }
    }

    // Count every expanded edge even when the two successors have
    // identical PCs. The entry and both roots share the same budget.
    const HEAD: &str = "machine arm64 test abi align 64:\n\tclobber x0,x1,x3\n\titerate one index w3 remaining w1\n\titerate two index w3 remaining w1\n\tentry:\n";
    #[test]
    fn charges_both_headers() {
        let diamond = |label: &str| {
            (0..8)
                .map(|i| format!("\t\tcbz w1,{label}{i}\n\t{label}{i}:\n"))
                .collect::<String>()
        };
        let exact = format!(
            "{HEAD}\t\tmov w3,#0\n\t\tb one\n\tone:\n{}\t\tb two\n\ttwo:\n{}\t\tret\n",
            diamond("a"),
            diamond("b")
        );
        // 2 + 511 + 511 steps.
        Entry::parse(&exact).unwrap();
        let noncursor = exact.replacen("remaining w1", "remaining w1+1", 1);
        assert!(
            Entry::parse(&noncursor)
                .err()
                .unwrap()
                .contains("requires a cursor group")
        );
        let over = exact.replace("entry:\n", "entry:\n\t\tmov w3,#0\n");
        assert!(
            Entry::parse(&over)
                .err()
                .unwrap()
                .contains("1024 path steps")
        );

        let code = |n| {
            format!(
                "{HEAD}\t\tb one\n\tone:\n{}\ttwo:\n{}\t\tret\n",
                "\t\tmov w3,#0\n".repeat(127),
                "\t\tmov w3,#0\n".repeat(n)
            )
        };
        assert_eq!(Entry::parse(&code(127)).unwrap().words.len(), 256);
        let bigger = Entry::parse(&code(128)).unwrap();
        assert_eq!(
            (bigger.words.len(), bigger.peak_words, bigger.path_steps),
            (257, 129, 257)
        );
        assert_eq!(Entry::parse(&code(255)).unwrap().peak_words, 256);
        assert!(
            Entry::parse(&code(256))
                .err()
                .unwrap()
                .contains("fragment exceeds")
        );
        // Both arms fit separately. Together they have 257 PCs.
        let arms = format!(
            "{HEAD}\t\tb one\n\tone:\n\t\tcbz w3,alt\n{}\t\tb two\n\talt:\n{}\ttwo:\n\t\tret\n",
            "\t\tmov w3,#0\n".repeat(127),
            "\t\tmov w3,#0\n".repeat(128)
        );
        assert!(
            Entry::parse(&arms)
                .err()
                .unwrap()
                .contains("fragment exceeds")
        );
        let shared = format!(
            "{HEAD}\t\tb one\n\tone:\n\t\tcbz w3,two\n\t\tb end\n\ttwo:\n{}\tend:\n{}\t\tret\n",
            "\t\tmov w3,#0\n".repeat(8),
            "\t\tmov w3,#0\n".repeat(250)
        );
        assert!(
            Entry::parse(&shared)
                .err()
                .unwrap()
                .contains("fragment exceeds")
        );
    }
}
