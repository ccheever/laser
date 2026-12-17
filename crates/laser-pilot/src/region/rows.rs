//! @ref LLP 0046.044.009#revision — one element for each group
//! of positions in an independently bound column.
use super::{Op, Region, Result, Source, Width, flow, register};
use std::fmt::Write;

#[derive(Clone, Copy)]
pub(super) struct Row {
    pub arg: usize,
    pub root: usize,
    pub cap: usize,
    pub anchor: usize,
    pub bits: u32,
    pub bytes: usize,
}

impl Region<'_> {
    pub(super) fn add_rows(&mut self, text: &str) -> Result<()> {
        let invalid = "expected rows column, ... = wN / 2 or wN / 4";
        let (names, count) = text.split_once('=').ok_or(invalid)?;
        let (reg, group) = count.split_once('/').ok_or(invalid)?;
        let (cap, Width::W) = register(reg.trim())? else {
            return Err(invalid.into());
        };
        let bits = match group.trim() {
            "2" => 1,
            "4" => 2,
            _ => return Err(invalid.into()),
        };
        let anchor = self
            .bindings
            .iter()
            .find_map(|&(r, s)| match s {
                Source::Length(i, 1) if r == cap => Some(i),
                _ => None,
            })
            .ok_or("rows require a bound whole slice length")?;
        for name in names.split(',').map(str::trim) {
            let arg = self
                .params
                .iter()
                .position(|p| p.slice && p.name == name)
                .ok_or_else(|| format!("unknown row slice {name}"))?;
            if anchor == arg
                || self.rows.iter().any(|t| t.arg == arg)
                || self.columns.iter().any(|c| c.arg == arg)
            {
                return Err(format!("conflicting row declaration for {name}"));
            }
            let roots: Vec<_> = self
                .bindings
                .iter()
                .filter_map(|&(r, s)| match s {
                    Source::Address(i, at) if i == arg => Some((r, at)),
                    _ => None,
                })
                .collect();
            let &[(root, None)] = roots.as_slice() else {
                return Err(format!("rows need one base binding for {name}"));
            };
            let size = self.params[arg].bytes;
            let bytes = size >> bits;
            if bytes == 0 || bytes << bits != size {
                return Err("fractional byte scale".into());
            }
            self.rows.push(Row {
                arg,
                root,
                anchor,
                cap,
                bits,
                bytes,
            });
        }
        Ok(())
    }

    // @ref LLP 0046.046.001#revision — resolve bases and units from
    // the header, with no assumption about the value in the index.
    pub(super) fn row_address(&self, args: &str) -> Result<String> {
        let invalid = "expected rowaddr xD, target, xIndex in anchor";
        let mut parts = args.split(',').map(str::trim);
        let (Some(dst), Some(name), Some(index), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(invalid.into());
        };
        let (index, anchor) = index.split_once(" in ").ok_or(invalid)?;
        let (d, Width::X) = register(dst)? else {
            return Err(invalid.into());
        };
        let (b, Width::X) = register(index.trim())? else {
            return Err(invalid.into());
        };
        let arg = self
            .params
            .iter()
            .position(|p| p.slice && p.name == name)
            .ok_or_else(|| format!("unknown address slice {name}"))?;
        let (root, unit, bytes) = if let Some(t) = self.rows.iter().find(|t| t.arg == arg) {
            (t.root, t.anchor, t.bytes)
        } else {
            let mut roots = self.bindings.iter().filter_map(|&(r, s)| match s {
                Source::Address(i, at) if i == arg => Some((r, at)),
                _ => None,
            });
            let (Some((root, None)), None) = (roots.next(), roots.next()) else {
                return Err(format!("rowaddr needs one base binding for {name}"));
            };
            (root, arg, self.params[arg].bytes)
        };
        let expected = &self.params[unit].name;
        if expected != anchor.trim() || !bytes.is_power_of_two() {
            return Err(format!(
                "address of {name} requires integral units in {expected}"
            ));
        }
        if b == root || d == b || d == root {
            return Err("rowaddr needs distinct destination, base and index registers".into());
        }
        Ok(format!(
            "add x{d}, x{root}, x{b}, lsl #{}",
            bytes.trailing_zeros()
        ))
    }

    pub(super) fn check_rows(&self) -> Result<()> {
        let mut roots = 0;
        let mut writes = 0;
        for ins in &self.code {
            writes |= flow::effects(ins.op, 0).1;
            if ins.expanded.is_some()
                && let Op::Add(_, a, ..) = ins.op
            {
                roots |= 1u64 << a;
            }
        }
        if roots & writes != 0 {
            return Err(format!(
                "rowaddr base x{} must remain stable",
                (roots & writes).trailing_zeros()
            ));
        }
        for &Row {
            arg,
            root,
            cap,
            bytes,
            ..
        } in &self.rows
        {
            let name = &self.params[arg].name;
            let mut used = false;
            for ins in &self.code {
                let (read, write) = flow::effects(ins.op, 0);
                let normalized = matches!(ins.op, Op::Lsr(d,a,0) if d==cap && a==cap);
                if write & (1 << root) != 0 || (write & (1 << cap) != 0 && !normalized) {
                    return Err(format!(
                        "row base x{root} and count w{cap} must remain stable"
                    ));
                }
                if read & (1 << root) != 0 {
                    if !matches!(ins.op,Op::Add(d,a,b,s) if a==root && b!=root && d!=b && 1u64<<s==bytes as u64)
                    {
                        return Err(format!(
                            "line {}: {name} requires {bytes} bytes per index unit at x{root}",
                            ins.line
                        ));
                    }
                    used = true;
                }
            }
            if !used {
                return Err(format!("unused row base for {name}"));
            }
        }
        Ok(())
    }

    pub(super) fn row_premise(&self, t: Row) -> String {
        let name = &self.params[t.arg].name;
        let anchor = &self.params[t.anchor].name;
        format!(
            "len({name}) * {} == len({anchor}), x{} = base({name}), {} bytes per index unit",
            1 << t.bits,
            t.root,
            t.bytes
        )
    }

    // This runs at binding, even on guarded trials and early exits.
    // Check the original byte counts before trusting a narrowed W value.
    pub(super) fn bind_rows(&self, out: &mut String) {
        let mut checked = std::collections::BTreeSet::new();
        for &Row {
            root,
            cap,
            arg,
            anchor,
            bytes,
            ..
        } in &self.rows
        {
            let width = self.params[anchor].bytes;
            let elem = self.params[arg].bytes;
            for i in [anchor, arg] {
                if checked.insert(i) {
                    writeln!(out, "if((__int128)frame.bounds[{i}][1]-frame.bounds[{i}][0]!=arg[{i}]) fail(\"row extent\");").unwrap();
                }
            }
            writeln!(out, "if((uint64_t)(uint32_t)frame.reg[{cap}][0]*{width}ULL!=arg[{anchor}] || \
                frame.reg[{root}][0]!=frame.bounds[{arg}][0] || arg[{arg}]%{elem}ULL || \
                (uint64_t)(uint32_t)frame.reg[{cap}][0]*{bytes}ULL!=arg[{arg}]) fail(\"row extent\");").unwrap();
        }
    }
}
