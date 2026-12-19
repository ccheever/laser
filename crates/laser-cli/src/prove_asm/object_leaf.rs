//! @ref LLP 0049.010.004#revision — an object observation for one
//! public definition. No conclusion about a later link or register values.
use super::native::run;
use std::{ops::Range, path::Path, process::Command};

pub(super) struct Table {
    listing: String,
    text: u64,
    macho: bool,
}

#[path = "cycles.rs"]
mod cycles;
use cycles::Layout;

pub(super) struct Report {
    pub words: Vec<u32>,
    pub starts: Vec<usize>,
    pub cleanup: Vec<usize>,
    pub single: bool,
    pub listing: String,
    pub count: usize,
    pub offset: Option<usize>,
    pub component: Vec<usize>,
    pub inner: Vec<usize>,
}

fn dump(file: &Path, options: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new("llvm-objdump");
    cmd.current_dir(file.parent().unwrap())
        .args(options)
        .arg(file.file_name().unwrap());
    String::from_utf8(run(&mut cmd)?).map_err(|e| e.to_string())
}

fn hex(s: &str) -> Result<u64, String> {
    u64::from_str_radix(s, 16).map_err(|_| format!("invalid object field {s:?}"))
}

impl Table {
    pub fn read(path: &Path) -> Result<Self, String> {
        let listing = dump(path, &["-htr"])?;
        let macho = cfg!(target_os = "macos");
        let fmt = if macho {
            "mach-o arm64"
        } else {
            "elf64-littleaarch64"
        };
        if !listing
            .lines()
            .any(|s| s.ends_with(&format!("file format {fmt}")))
        {
            return Err(format!("expected {fmt} object"));
        }
        let section = if macho { "__text" } else { ".text" };
        let mut matches = listing
            .lines()
            .map(|s| s.split_whitespace().collect::<Vec<_>>())
            .filter(|r| r.get(1) == Some(&section));
        let row = matches.next().ok_or("missing native text")?;
        let [_, _, size, addr, "TEXT"] = row.as_slice() else {
            return Err("unexpected native text header".into());
        };
        if matches.next().is_some() || hex(addr)? != 0 {
            return Err("ambiguous text section".into());
        }
        let text = hex(size)?;
        Ok(Self {
            listing,
            macho,
            text,
        })
    }

    fn symbols(&self) -> Result<impl Iterator<Item = Vec<&str>>, String> {
        let (_, tab) = self
            .listing
            .split_once("SYMBOL TABLE:\n")
            .ok_or("missing native symbols")?;
        Ok(tab
            .lines()
            .take_while(|s| !s.trim().is_empty())
            .map(|s| s.split_whitespace().collect()))
    }

    pub fn export(&self, name: &str) -> Result<Range<u64>, String> {
        let mut found = self.symbols()?.filter(|r| r.last() == Some(&name));
        let row = found
            .next()
            .ok_or_else(|| format!("missing native definition of {name}"))?;
        if found.next().is_some() {
            return Err(format!("ambiguous definition of {name}"));
        }
        let (start, end) = match row.as_slice() {
            [pos, "g", "F", "__TEXT,__text", _] if self.macho => {
                let start = hex(pos)?;
                let mut end = self.text;
                for sym in self.symbols()? {
                    if !sym.contains(&"__TEXT,__text") {
                        continue;
                    }
                    let addr = hex(sym[0])?;
                    if addr > start {
                        end = end.min(addr);
                    }
                    if addr == start && sym != row && !(addr == 0 && sym.last() == Some(&"ltmp0")) {
                        return Err(format!("ambiguous text start for {name}"));
                    }
                }
                if end != self.text
                    && !self.symbols()?.any(|sym| {
                        matches!(sym.as_slice(), [addr, "l" | "g", "F", "__TEXT,__text", name]
                        if hex(addr) == Ok(end) && name.starts_with('_'))
                    })
                {
                    return Err(format!("unrecognized text boundary after {name}"));
                }
                (start, end)
            }
            [pos, "g", "F", ".text", size, _] if !self.macho => {
                let start = hex(pos)?;
                let end = start
                    .checked_add(hex(size)?)
                    .ok_or("symbol extent overflow")?;
                for sym in self.symbols()? {
                    if sym == row || !sym.contains(&".text") || !sym.contains(&"F") {
                        continue;
                    }
                    let [pos, _, "F", ".text", size, _] = sym.as_slice() else {
                        return Err("unsupported text definition".into());
                    };
                    let addr = hex(pos)?;
                    let limit = addr
                        .checked_add(hex(size)?)
                        .ok_or("symbol extent overflow")?;
                    if addr < end && (addr >= start || limit > start) {
                        return Err(format!("overlapping text definition for {name}"));
                    }
                }
                (start, end)
            }
            _ => return Err(format!("unsupported public symbol {name}")),
        };
        if end <= start || start % 4 != 0 || end % 4 != 0 || end > self.text {
            return Err(format!("invalid extent for {name}"));
        }
        Ok(start..end)
    }

    fn relocations(&self, range: &Range<u64>) -> Result<(), String> {
        self.calls(range, None).map(|_| ())
    }

    // @ref LLP 0049.016.001#revision — an import can never satisfy
    // a leaf demand. Resolve only exact, zero-addend call relocations.
    fn calls(&self, range: &Range<u64>, import: Option<&str>) -> Result<Vec<usize>, String> {
        if let Some(name) = import {
            let found = self
                .symbols()?
                .filter(|s| s.last() == Some(&name))
                .collect::<Vec<_>>();
            if found.len() != 1 || !matches!(found[0].as_slice(), ["0000000000000000", "*UND*", _])
            {
                return Err(format!("expected one undefined import {name}"));
            }
        }
        let mut calls = Vec::new();
        let header = if self.macho {
            "RELOCATION RECORDS FOR [__text]:"
        } else {
            "RELOCATION RECORDS FOR [.text]:"
        };
        for table in self.listing.split(header).skip(1) {
            let mut rows = table
                .trim_start()
                .lines()
                .take_while(|s| !s.trim().is_empty());
            if !rows.next().is_some_and(|s| s.starts_with("OFFSET")) {
                return Err("unknown relocation layout".into());
            }
            for row in rows {
                let offset = hex(row
                    .split_whitespace()
                    .next()
                    .ok_or("missing relocation offset")?)?;
                if range.contains(&offset) {
                    let Some(name) = import else {
                        return Err(format!("relocation at {offset:#x}"));
                    };
                    let site = ((offset - range.start) / 4) as usize;
                    let fields: Vec<_> = row.split_whitespace().collect();
                    if !self.macho
                        || offset % 4 != 0
                        || calls.contains(&site)
                        || !matches!(fields.as_slice(), [_, "ARM64_RELOC_BRANCH26", target] if *target==name)
                    {
                        return Err(format!(
                            "unexpected relocation {row}, expected one direct call to {name}"
                        ));
                    }
                    calls.push(site);
                }
            }
        }
        if import.is_some() && calls.is_empty() {
            return Err("no relocation for required import".into());
        }
        calls.sort_unstable();
        Ok(calls)
    }

    pub fn imported(
        &self,
        file: &Path,
        name: &str,
        import: &str,
    ) -> Result<(Vec<u32>, Vec<usize>), String> {
        let range = self.export(name)?;
        let calls = self.calls(&range, Some(import))?;
        let (_, words) = self.instructions(file, name, &range, "-dz")?;
        let (seen, _) = flow(&words, &calls)?;
        if !calls.iter().all(|&pc| seen[pc]) {
            return Err(format!("unreachable call to {import}"));
        }
        Ok((words, calls))
    }

    // @ref LLP 0049.017.013.004#the-visit-contract
    // Keep imported calls and ordinary leaves separate. Only the public
    // interval may BL. Check the unmodified displacement before using
    // a fallthrough edge for caller reachability.
    pub(super) fn local_calls(
        &self,
        file: &Path,
        name: &str,
        starts: &[usize],
    ) -> Result<(String, Vec<u32>), String> {
        let range = self.export(name)?;
        self.relocations(&range)?;
        let (listing, words) = self.instructions(file, name, &range, "-drz")?;
        let mut bounds = vec![0];
        bounds.extend_from_slice(starts);
        bounds.push(words.len());
        let mut called = vec![false; starts.len()];
        for span in bounds.windows(2) {
            let mut body = words
                .get(span[0]..span[1])
                .filter(|s| !s.is_empty())
                .ok_or("empty local interval")?
                .to_vec();
            let mut sites = Vec::new();
            if span[0] == 0 {
                for (pc, word) in body.iter_mut().enumerate() {
                    if *word >> 26 == 37 {
                        let delta = ((*word << 6) as i32) >> 6;
                        let index = pc
                            .checked_add_signed(delta as isize)
                            .and_then(|to| starts.binary_search(&to).ok())
                            .ok_or("BL outside declared procedures")?;
                        called[index] = true;
                        sites.push(pc);
                        *word = 0x94000000;
                    }
                }
            }
            if flow(&body, &sites)?.0.contains(&false) {
                return Err("unreachable local instruction".into());
            }
        }
        if called.contains(&false) {
            return Err("uncalled local procedure".into());
        }
        Ok((format!("{}\n{listing}", self.listing), words))
    }

    pub fn inspect(
        &self,
        file: &Path,
        name: &str,
        wanted: Option<&[u32]>,
        packets: &[&[u32]],
        inner: bool,
        width: Option<usize>,
    ) -> Result<Report, String> {
        let range = self.export(name)?;
        self.relocations(&range)?;
        let (listing, words) = self.instructions(file, name, &range, "-drz")?;
        let Layout {
            offset,
            component,
            inner: interval,
            starts,
            cleanup,
            single,
        } = if inner || packets.len() > 1 {
            let (seen, edges) = flow(&words, &[])?;
            cycles::packets(&words, packets, &edges, &seen, inner)?
        } else {
            placement(&words, wanted, !packets.is_empty(), width)?
        };
        Ok(Report {
            starts,
            cleanup,
            single,
            component,
            inner: interval,
            listing: format!("{}\n{listing}", self.listing),
            count: words.len(),
            words,
            offset,
        })
    }

    fn instructions(
        &self,
        file: &Path,
        name: &str,
        range: &Range<u64>,
        flags: &str,
    ) -> Result<(String, Vec<u32>), String> {
        let listing = dump(file, &[flags, &format!("--disassemble-symbols={name}")])?;
        let mut body = listing
            .lines()
            .skip_while(|s| !s.ends_with(&format!(" <{name}>:")));
        let first = body.next().ok_or("missing disassembly")?;
        if hex(first.split_whitespace().next().unwrap())? != range.start {
            return Err("wrong function start".into());
        }
        let mut words = vec![];
        for line in body.filter(|s| !s.trim().is_empty()) {
            let mut fields = line.split_whitespace();
            let address = fields
                .next()
                .and_then(|s| s.strip_suffix(':'))
                .ok_or("unrecognized listing")?;
            let word = fields.next().ok_or("missing instruction word")?;
            let op = fields.next().ok_or("missing mnemonic")?;
            if hex(address)? != range.start + 4 * words.len() as u64
                || word.len() != 8
                || op.starts_with('.')
                || op.starts_with('<')
                || op == "udf"
            {
                return Err(format!("incomplete or unsupported instruction {line}"));
            }
            words.push(hex(word)? as u32);
        }
        if range.end - range.start != 4 * words.len() as u64 {
            return Err("incomplete function extent".into());
        }
        Ok((listing, words))
    }
}

enum Edge {
    Next,
    Return,
    Jump(usize, bool),
}

fn edge(pc: usize, word: u32, n: usize) -> Result<Edge, String> {
    if word >> 16 == 0 {
        return Err("undefined instruction".into());
    }
    // Only the direct B, B.cond, CB and TB families can branch inside.
    // Reject the rest of the branch/exception/system group except
    // the canonical return (x30) and padding NOP.
    if word == 0xd65f03c0 {
        return Ok(Edge::Return);
    }
    if word == 0xd503201f || word & 0x1c00_0000 != 0x1400_0000 {
        return Ok(Edge::Next);
    }
    let (displacement, conditional) = if word >> 26 == 0b000101 {
        (((word << 6) as i32) >> 6, false)
    } else if word & 0xff00_0010 == 0x5400_0000 {
        // Both AL and NV always branch on AArch64.
        (((word << 8) as i32) >> 13, word & 0xe != 0xe)
    } else if word & 0x7e00_0000 == 0x3400_0000 {
        (((word << 8) as i32) >> 13, true)
    } else if word & 0x7e00_0000 == 0x3600_0000 {
        (((word << 13) as i32) >> 18, true)
    } else {
        return Err(format!("call or unsupported transfer at +{:#x}", pc * 4));
    };
    let to = pc
        .checked_add_signed(displacement as isize)
        .filter(|&i| i < n)
        .ok_or("branch escapes function")?;
    Ok(Edge::Jump(to, conditional))
}

#[cfg(test)]
fn check(words: &[u32], wanted: Option<&[u32]>) -> Result<Option<usize>, String> {
    inspect_words(words, wanted, false).map(|(offset, _)| offset)
}

#[cfg(test)]
fn inspect_words(
    words: &[u32],
    wanted: Option<&[u32]>,
    require_cycle: bool,
) -> Result<(Option<usize>, Vec<usize>), String> {
    let layout = placement(words, wanted, require_cycle, None)?;
    Ok((layout.offset, layout.component))
}

fn flow(words: &[u32], calls: &[usize]) -> Result<(Vec<bool>, Vec<Edge>), String> {
    let mut pending = vec![0usize];
    let mut seen = vec![false; words.len()];
    let mut returns = false;
    let edges = words
        .iter()
        .enumerate()
        .map(|(i, &w)| {
            if calls.binary_search(&i).is_ok() {
                // BL returns to the next instruction under the imported ABI.
                if w != 0x94000000 {
                    return Err("expected BL with zero addend".into());
                }
                Ok(Edge::Next)
            } else {
                edge(i, w, words.len())
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    while let Some(pc) = pending.pop() {
        if pc >= seen.len() {
            return Err("reachable fallthrough escapes function".into());
        }
        if std::mem::replace(&mut seen[pc], true) {
            continue;
        }
        match edges[pc] {
            Edge::Next => pending.push(pc + 1),
            Edge::Return => returns = true,
            Edge::Jump(to, conditional) => {
                pending.push(to);
                if conditional {
                    pending.push(pc + 1)
                }
            }
        }
    }
    if !returns {
        return Err("no reachable return".into());
    }
    Ok((seen, edges))
}

fn placement(
    words: &[u32],
    wanted: Option<&[u32]>,
    require_cycle: bool,
    width: Option<usize>,
) -> Result<Layout, String> {
    let (seen, edges) = flow(words, &[])?;
    let Some(pattern) = wanted else {
        return if require_cycle {
            Err("missing loop pattern".into())
        } else {
            Ok(Layout::default())
        };
    };
    if pattern.is_empty() {
        return Err("empty selected body".into());
    }
    if let Some(width) = width {
        return cycles::inspect(words, pattern, &edges, &seen, width);
    }
    let mut hits = words
        .windows(pattern.len())
        .enumerate()
        .filter(|(_, w)| *w == pattern);
    let (start, _) = hits.next().ok_or("selected words absent from operation")?;
    let end = start + pattern.len();
    if hits.next().is_some()
        || !seen[start..end].iter().all(|&x| x)
        || edges
            .iter()
            .any(|e| matches!(e,Edge::Jump(i,_) if start<*i && *i<end))
    {
        return Err("ambiguous, unreachable or split machine sequence".into());
    }
    let component = if require_cycle {
        cycle(&edges, start, end)?
    } else {
        vec![]
    };
    Ok(Layout {
        offset: Some(4 * start),
        component,
        ..Default::default()
    })
}

// @ref LLP 0049.011.001#cycle-budget — only a static structural bound.
fn cycle(edges: &[Edge], start: usize, end: usize) -> Result<Vec<usize>, String> {
    if end >= edges.len() || !edges[start..end].iter().all(|e| matches!(e, Edge::Next)) {
        return Err("loop pattern must fall through".into());
    }
    let mut forward = vec![vec![]; edges.len()];
    let mut reverse = vec![vec![]; edges.len()];
    for (i, e) in edges.iter().enumerate() {
        if let Edge::Jump(to, _) = *e {
            forward[i].push(to);
            reverse[to].push(i);
        }
        if matches!(e, Edge::Next | Edge::Jump(_, true)) && i + 1 < edges.len() {
            forward[i].push(i + 1);
            reverse[i + 1].push(i);
        }
    }
    fn visit(graph: &[Vec<usize>], root: usize) -> Vec<bool> {
        let mut stack = vec![root];
        let mut seen = vec![false; graph.len()];
        while let Some(i) = stack.pop() {
            if !std::mem::replace(&mut seen[i], true) {
                stack.extend_from_slice(&graph[i]);
            }
        }
        seen
    }
    // Once the end reaches the start, their forward sets coincide.
    let after = visit(&forward, end);
    if !after[start]
        || !edges
            .iter()
            .enumerate()
            .any(|(i, e)| after[i] && matches!(e, Edge::Return))
    {
        return Err("selected sequence needs a cycle with a path to return".into());
    }
    let back = visit(&reverse, start);
    Ok((0..edges.len())
        .filter(|&i| after[i] && back[i])
        .map(|i| 4 * i)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    const RET: u32 = 0xd65f03c0;
    const NOP: u32 = 0xd503201f;
    const ADD: u32 = 0x8b010000;

    // @ref LLP 0049.016.007#revision — outlining either private
    // hop must override an apparently successful inline request.
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn reject_private_hops_and_tail_transfers() {
        let dir = std::env::temp_dir().join(format!("value-hops-{}", std::process::id()));
        let stage =
            crate::native_bundle::Bundle::new(Some(&dir), Some(&dir.join("lib.a"))).unwrap();
        let c = stage.temp("hops.c");
        let o = stage.temp("hops.o");
        std::fs::write(
            &c,
            r#"
typedef struct { unsigned long status, value; } Pair;
#define NEVER __attribute__((noinline))
#define INLINE __attribute__((always_inline))
static NEVER unsigned local(unsigned long x, unsigned long *slot) {
    *slot = x + 1;
    return x == 1;
}
static INLINE Pair callee(unsigned long x) {
    unsigned long value = 0;
    unsigned code = local(x, &value);
    return (Pair){code, code ? 0 : value};
}
Pair retained_worker(unsigned long x) {
    Pair p;
    [[clang::always_inline]] p = callee(x);
    return p;
}
static NEVER unsigned caller(unsigned long x, unsigned long *slot) {
    *slot = x + 2;
    return x == 2;
}
Pair retained_caller(unsigned long x) {
    unsigned long value = 0;
    unsigned code = caller(x, &value);
    return (Pair){code, code ? 0 : value};
}
extern Pair elsewhere(unsigned long);
Pair tail(unsigned long x) { return elsewhere(x); }
Pair leaf(unsigned long x) { return (Pair){0, x+1}; }
"#,
        )
        .unwrap();
        run(Command::new("clang")
            .args(["-O3", "-std=c11", "-c"])
            .arg(c)
            .arg("-o")
            .arg(&o))
        .unwrap();
        let table = Table::read(&o).unwrap();
        let check = |name| table.inspect(&o, name, None, &[], false, None);
        check("_leaf").unwrap();
        for name in ["_retained_worker", "_retained_caller", "_tail"] {
            let e = check(name).err().unwrap();
            assert!(
                e.contains("relocation")
                    || e.contains("escapes")
                    || e.contains("call or unsupported"),
                "{name}: {e}"
            );
        }
    }

    #[test]
    fn immediate_iteration_keeps_the_flush_cycle_separate() {
        let pair: &[&[u32]] = &[&[ADD], &[NOP, NOP]];
        let cond = |delta: i32| 0x54000001 | ((delta as u32 & 0x7ffff) << 5);
        let check = |w: &[u32], inner: bool| {
            let (seen, edges) = flow(w, &[])?;
            cycles::packets(w, pair, &edges, &seen, inner)
        };
        // Either bypass the whole loop or flush after both packets.
        // Index 4 exits early and index 5 repeats the immediate loop.
        let words = [cond(7), ADD, NOP, NOP, cond(2), cond(-4), cond(-5), RET];
        let ok = check(&words, true).unwrap();
        assert_eq!(ok.starts, [4, 8]);
        assert_eq!(ok.inner, [4, 8, 12, 16, 20]);
        assert_eq!(ok.component, [4, 8, 12, 16, 20, 24]);
        assert!(check(&words, false).is_err());
        // CB(N)Z on the zero register is a structural branch, even
        // when execution will always fall through to the flush.
        let mut always_flush = words;
        always_flush[5] = 0xb5ffff9f; // cbnz xzr, -16
        assert!(check(&always_flush, true).is_ok());
        // The first candidate exits backward to an outer header.
        // Even if a later latch would fit, do not try a second one.
        let outer = [cond(6), ADD, NOP, NOP, cond(-4), cond(-4), RET];
        assert!(check(&outer, true).is_err());
        // An early side exit after both operations is allowed. The
        // enclosing component skips the disconnected word at index 5.
        let gap = [ADD, NOP, NOP, cond(3), cond(-4), RET, cond(-6), RET];
        let layout = check(&gap, true).unwrap();
        assert_eq!(layout.component, [0, 4, 8, 12, 16, 24]);
        assert_eq!(layout.inner.len(), 5);
        // Global flow has an escape but the reachable packet component
        // is closed. A return on another path cannot be used as evidence.
        let closed = [cond(6), ADD, NOP, NOP, cond(-3), 0x17fffffc, RET];
        let err = check(&closed, true).err().unwrap();
        assert!(err.contains("path to return"), "{err}");
        for bad in [
            &[ADD, cond(4), NOP, NOP, cond(-4), RET][..],
            &[ADD, NOP, NOP, cond(-3), cond(-2), RET],
            &[ADD, NOP, NOP, cond(-3), RET, cond(-2)],
            &[ADD, NOP, NOP, cond(-3), RET, cond(-3)],
            &[ADD, NOP, NOP, cond(-3), RET, ADD],
            &[ADD, NOP, NOP, cond(-3), 0x17fffffc, RET],
            &[ADD, NOP, NOP, cond(-3) | 14, RET],
            &[ADD, NOP, NOP, (cond(-3) & !1) | 14, RET],
            &[ADD, NOP, NOP, 0x17fffffd, RET],
            &[cond(4), ADD, NOP, NOP, RET],
        ] {
            assert!(check(bad, true).is_err(), "{bad:x?}");
        }
    }

    #[test]
    fn multiple_packets_need_one_uninterrupted_path_in_address_order() {
        let check = |w: &[u32], patterns: &[&[u32]]| {
            let (seen, edges) = flow(w, &[])?;
            cycles::packets(w, patterns, &edges, &seen, false)
        };
        let back = 0x54ffffa1; // b.ne -12
        let body = [ADD, NOP, NOP, back, RET];
        let pair: &[&[u32]] = &[&[ADD], &[NOP, NOP]];
        let ok = check(&body, pair).unwrap();
        assert_eq!(ok.starts, [0, 4]);
        assert_eq!(ok.component, [0, 4, 8, 12]);
        assert!(check(&body, &[&[NOP, NOP], &[ADD]]).is_err());
        assert!(check(&body, &[&[ADD, NOP], &[NOP, NOP]]).is_err());
        assert!(check(&body, &[&[ADD], &[NOP, NOP, back]]).is_err());
        assert!(check(&body, &[&[ADD], &[NOP]]).is_err());
        assert!(check(&body, &[&[NOP, NOP], &[NOP, NOP]]).is_err());
        assert!(check(&[ADD, NOP, ADD, back, RET], &[&[ADD], &[ADD]]).is_ok());
        // Different lengths, legal intervening word, then a side exit past both.
        assert!(
            check(
                &[ADD, 0xd2800000, NOP, NOP, 0x54000040, 0x54ffff61, RET],
                pair
            )
            .is_ok()
        );
        // bypass of second packet, interior entry, detached packet, cleanup copy
        for w in [
            &[ADD, 0x54000060, NOP, NOP, 0x54ffff81, RET][..],
            &[0x54000060, ADD, NOP, NOP, back, RET],
            &[ADD, 0x54ffffe1, NOP, NOP, 0x54ffffc1, RET],
            &[ADD, NOP, NOP, back, ADD, RET],
            &[ADD, NOP, NOP, back, RET, ADD],
        ] {
            assert!(check(w, pair).is_err(), "{w:x?}");
        }
    }

    #[test]
    fn word_cycle_requires_a_back_path_and_an_exit() {
        let inspect = |ws: &[u32]| inspect_words(ws, Some(&[ADD]), true);
        let again = 0x54ffffe1; // b.ne -4
        assert_eq!(
            inspect(&[NOP, ADD, again, RET]).unwrap(),
            (Some(4), vec![4, 8])
        );
        assert!(inspect(&[ADD, NOP, again, RET]).is_err()); // preheader
        assert!(inspect(&[ADD, RET]).is_err());
        assert!(inspect(&[0x54000060, ADD, 0x17ffffff, RET]).is_err()); // no exit
        assert!(inspect(&[RET, ADD, again, RET]).is_err());
        assert!(inspect(&[ADD, again, RET, ADD]).is_err());
        assert!(inspect(&[NOP, again, RET]).is_err());
        assert!(inspect_words(&[ADD, again, RET], Some(&[ADD, again]), true).is_err());
        for always in [0x54ffffee, 0x54ffffef] {
            // b.al / b.nv -4 cannot reach the following return, though
            // the entry's first branch reaches it without entering the cycle.
            assert!(inspect(&[0x54000060, ADD, always, RET]).is_err());
        }
        // Bypassing the loop or overwriting x0 is intentionally possible.
        assert_eq!(
            inspect(&[0x54000060, ADD, again, 0xd2800000, RET])
                .unwrap()
                .1,
            vec![4, 8]
        );
    }

    #[test]
    fn only_closed_direct_edges_and_one_reachable_copy() {
        assert_eq!(
            check(&[ADD, 0xb5ffffe0, RET], Some(&[ADD])).unwrap(),
            Some(0)
        );
        assert_eq!(
            check(&[0x54000060, ADD, ADD, RET, NOP], Some(&[ADD, ADD])).unwrap(),
            Some(4)
        );
        // The conditional can bypass the sequence. This is deliberately
        // a test of structural reachability, not dominance.
        // A later write to x0 can destroy ADD's result. Register
        // dataflow stays outside this structural assertion as well.
        assert_eq!(
            check(&[ADD, 0xd2800000, RET], Some(&[ADD])).unwrap(),
            Some(0)
        );
        for code in [
            &[0x14000002, RET][..],
            &[0x17ffffff, RET],
            &[0x94000001, RET],
            &[0xd63f0000, RET],
            &[0xd61f0000, RET],
            &[0xd65f0000, RET],
            &[0xd4000001, RET],
            &[0xd4200000, RET],
            &[0x14000000, RET],
            &[0x5400000e, RET],
            &[0x5400000f, RET],
            &[0x54000040, RET],
            &[0x36000040, RET],
            &[0x34000000],
            &[RET, 0x94000000],
        ] {
            assert!(check(code, None).is_err(), "{code:x?}")
        }
        for code in [
            &[RET, ADD, ADD][..],
            &[NOP, ADD, RET],
            &[0x5400006e, ADD, ADD, RET],
            &[0x5400006f, ADD, ADD, RET],
            &[ADD, ADD, ADD, RET],
            &[0x54000040, ADD, ADD, RET],
            &[0x14000002, ADD, ADD, RET],
        ] {
            assert!(check(code, Some(&[ADD, ADD])).is_err(), "{code:x?}")
        }
    }

    #[test]
    fn adjacent_symbols_aliases_and_relocations() {
        let mut table = Table {
            macho: true,
            text: 32,
            listing: String::from(
                "SYMBOL TABLE:\n0000 l F __TEXT,__text ltmp0\n0000 g F __TEXT,__text _a\n000c g F __TEXT,__text _b\n\nRELOCATION RECORDS FOR [__text]:\nOFFSET TYPE VALUE\n000c ARM64_RELOC_BRANCH26 _c\n",
            ),
        };
        assert_eq!(table.export("_a").unwrap(), 0..12);
        assert!(table.relocations(&(0..12)).is_ok());
        assert!(table.relocations(&(12..32)).is_err());
        for label in [
            "0004 l F __TEXT,__text ltmp1",
            "0004 l O __TEXT,__text literal",
        ] {
            let original = table.listing.clone();
            table.listing = original.replace("000c g F", &format!("{label}\n000c g F"));
            assert!(table.export("_a").is_err());
            table.listing = original;
        }
        table.listing = table.listing.replace("000c g F", "0000 g F");
        assert!(table.export("_a").is_err());
    }

    #[test]
    fn elf_function_extents_must_be_distinct() {
        for start in ["0000", "0004", "0008"] {
            let table = Table {
                macho: false,
                text: 16,
                listing: format!(
                    "SYMBOL TABLE:\n0000 g F .text 0008 a\n{start} g F .text 0008 b\n"
                ),
            };
            for f in ["a", "b"] {
                assert_eq!(table.export(f).is_ok(), start == "0008");
            }
        }
    }
}
