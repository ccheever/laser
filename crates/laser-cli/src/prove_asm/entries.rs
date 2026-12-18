//! @ref LLP 0049.016.001#revision — post-link comparison against a
//! freshly checked graph. No assumption about which path a client runs.
use super::{Bundle, LoopWords, blake3_hex, fs, image, io, is_valid_symbol_prefix, jstr, native};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    process::Command,
};

pub(super) struct Request<'a> {
    file: &'a Path,
    snapshot: Vec<u8>,
    digest: String,
    pub calls: BTreeMap<&'a str, &'a str>,
    names: BTreeSet<&'a str>,
}

pub(super) struct Target {
    pub function: String,
    pub symbol: String,
    pub member: String,
    pub words: Vec<u32>,
    pub calls: Vec<usize>,
}

impl<'a> Request<'a> {
    pub fn parse(
        file: Option<&'a str>,
        imports: Option<&'a str>,
        graph: bool,
        leaves: Option<&'a str>,
        cycle: Option<&LoopWords<'a>>,
        fold: bool,
    ) -> Result<Option<Self>, String> {
        let Some(path) = file else {
            if imports.is_some() {
                return Err("--require-linked-call needs --require-linked-entries".into());
            }
            return Ok(None);
        };
        if !cfg!(all(target_os = "macos", target_arch = "aarch64")) || !graph || fold {
            return Err("--require-linked-entries needs a checked Darwin Arm64 graph without --require-linked-fold".into());
        }
        let mut names: BTreeSet<_> = leaves.into_iter().flat_map(|l| l.split(',')).collect();
        if let Some(q) = cycle {
            names.insert(q.caller);
        }
        let mut calls = BTreeMap::new();
        for pair in imports.into_iter().flat_map(|x| x.split(',')) {
            let bad = "--require-linked-call expects separate module.function=_symbol entries";
            let (f, s) = pair.split_once('=').ok_or(bad)?;
            let (module, name) = f.split_once('.').ok_or(bad)?;
            if ![module, name, s].into_iter().all(is_valid_symbol_prefix)
                || !s.starts_with('_')
                || !names.insert(f)
            {
                return Err(bad.into());
            }
            calls.insert(f, s);
        }
        if names.is_empty() {
            return Err("--require-linked-entries needs --require-object-leaf, --require-loop-words or --require-linked-call".into());
        }
        let file = Path::new(path);
        if !file.is_file() {
            return Err("--require-linked-entries expects a regular executable image".into());
        }
        let snapshot = fs::read(file).map_err(io)?;
        let digest = blake3_hex(&snapshot);
        Ok(Some(Self {
            file,
            snapshot,
            digest,
            calls,
            names,
        }))
    }

    pub fn unchanged(&self) -> Result<(), String> {
        if fs::read(self.file).map_err(io)? != self.snapshot {
            return Err("--require-linked-entries image changed during replay".into());
        }
        Ok(())
    }

    pub fn check(
        &self,
        stage: &Bundle,
        targets: Vec<Target>,
        other: Vec<String>,
    ) -> Result<String, String> {
        if targets.len() != self.names.len()
            || targets
                .iter()
                .map(|t| t.function.as_str())
                .collect::<BTreeSet<_>>()
                != self.names
        {
            return Err("--require-linked-entries missing requested public entries".into());
        }
        let symbols = image::symbols(&self.snapshot)
            .ok_or("--require-linked-entries expected Darwin Arm64 executable")?;
        let stubs = if self.calls.is_empty() {
            BTreeMap::new()
        } else {
            let path = stage.temp("linked.image");
            fs::write(&path, &self.snapshot).map_err(io)?;
            stubs(&path)?
        };
        let mut rows = Vec::new();
        for t in targets {
            let name = &t.symbol;
            let bytes = t.words.len() * 4;
            let (addr, start) = symbols.entry(name, bytes).ok_or_else(|| {
                format!(
                    "--require-linked-entries expected one Darwin Arm64 executable entry {name}"
                )
            })?;
            let text = &self.snapshot[start..start + bytes];
            let import = self.calls.get(t.function.as_str());
            let mut sites = Vec::new();
            for (i, (&word, raw)) in t.words.iter().zip(text.chunks_exact(4)).enumerate() {
                let actual = u32::from_le_bytes(raw.try_into().unwrap());
                if t.calls.binary_search(&i).is_ok() {
                    let Some(&symbol) = import else {
                        return Err("unexpected import".into());
                    };
                    let pc = addr + 4 * i as u64;
                    let Some((dest, index)) = branch(pc, actual).and_then(|d| {
                        let (index, stub) = stubs.get(&d)?;
                        (stub == symbol && symbols.imports(*index, symbol)).then_some((d, *index))
                    }) else {
                        return Err(format!(
                            "--require-linked-call {name} at +{} expected stub for imported {symbol}",
                            4 * i
                        ));
                    };
                    sites.push(format!(
                        r#"{{"offset":{},"stub_address":{dest},"symbol_index":{index},"indirect_symbol":{}}}"#,
                        4 * i, jstr(symbol)
                    ));
                } else if actual != word {
                    return Err(format!(
                        "--require-linked-entries {name} differs from object at byte {}",
                        4 * i
                    ));
                }
            }
            if import.is_some() == sites.is_empty() {
                return Err(format!("wrong linked call count for {name}"));
            }
            let policy = if import.is_some() {
                "direct_import"
            } else {
                "call_free"
            };
            rows.push(format!(r#"{{"function":{},"symbol":{},"member":{},"address":{addr},"bytes":{bytes},"text_blake3":"{}","policy":"{policy}","calls":[{}]}}"#,
                jstr(&t.function),jstr(name),jstr(&t.member),blake3_hex(text),sites.join(",")));
        }
        Ok(format!(
            r#""linked_entries":{{"image_blake3":"{}","binding_verified":false,"scope":"Object extent at named entry. Only declared BL relocations may change, checked to indirect symbol stubs. No dynamic binding, provenance, execution or caller proof.","entries":[{}],"unchecked_public":[{}]}},"#,
            self.digest,
            rows.join(","),
            other.iter().map(|s| jstr(s)).collect::<Vec<_>>().join(",")
        ))
    }
}

fn branch(pc: u64, w: u32) -> Option<u64> {
    if w >> 26 != 0b100101 {
        return None;
    }
    let disp = (((w << 6) as i32) >> 6) as i64;
    pc.checked_add_signed(disp * 4)
}

// Use the same trusted LLVM reader as the object check. A GOT entry
// with the right name is not evidence for a branch to a stub.
fn stubs(path: &Path) -> Result<BTreeMap<u64, (u32, String)>, String> {
    let bytes = native::run(
        Command::new("llvm-objdump")
            .args(["--macho", "--indirect-symbols"])
            .arg(path),
    )?;
    let text = String::from_utf8(bytes).map_err(|e| e.to_string())?;
    let mut headers = text
        .lines()
        .enumerate()
        .filter(|(_, line)| line.starts_with("Indirect symbols for (__TEXT,__stubs) "));
    let bad = "missing or ambiguous indirect stub table";
    let (line, head) = headers.next().ok_or(bad)?;
    if headers.next().is_some() {
        return Err(bad.into());
    }
    let n = head
        .split_whitespace()
        .nth(4)
        .and_then(|s| s.parse::<usize>().ok())
        .ok_or(bad)?;
    let mut entries = BTreeMap::new();
    for row in text.lines().skip(line + 2).take(n) {
        let cols = row.split_whitespace().collect::<Vec<_>>();
        let [address, index, name] = cols.as_slice() else {
            return Err(bad.into());
        };
        let address =
            u64::from_str_radix(address.strip_prefix("0x").ok_or(bad)?, 16).map_err(|_| bad)?;
        let index = index.parse::<u32>().map_err(|_| bad)?;
        if address % 4 != 0 || entries.insert(address, (index, (*name).into())).is_some() {
            return Err(bad.into());
        }
    }
    if entries.len() != n {
        return Err(bad.into());
    }
    Ok(entries)
}
