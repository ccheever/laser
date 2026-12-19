// @ref LLP 0049.017.012.002#consecutive-ranges-in-one-entry
// The source fixes range order, setup bindings and result order. An
// iterate declaration chooses physical locations for existing locals.
use super::{Result, U32, expanded, first, points, stmts, term};
use laser_ir::{IrFunction, IrModule, IrStmt, OwnershipKind, PureExpr, Ty};
use laser_pilot::region::entry::Entry;

pub(super) fn pair(m: &IrModule, ty: Ty) -> bool {
    let [r] = m.records.as_slice() else {
        return false;
    };
    r.is_pub
        && r.defining_mod.is_none()
        && ty == Ty::Record(r.id)
        && r.ownership == OwnershipKind::Copy
        && r.size == 8
        && r.align == 4
        && r.fields.len() == 2
        && r.fields
            .iter()
            .enumerate()
            .all(|(j, f)| f.ty == U32 && f.offset == j as u32 * 4 && f.size == 4 && f.align == 4)
}

pub(super) fn program(
    f: &IrFunction,
    entry: &Entry,
    args: &[String],
    roots: &[usize],
    output: usize,
) -> Result<String> {
    let [
        prefix @ ..,
        IrStmt::Return {
            value: Some(result),
            ..
        },
    ] = f.body.as_slice()
    else {
        return Err("ranges require one final return".into());
    };
    let results = match (f.ret_ty, result) {
        (U32, x) => vec![term(x)?],
        (Ty::Record(id), PureExpr::RecordLit { record, fields, .. })
            if *record == id && fields.len() == 2 =>
        {
            // laser-ir/src/constructors.rs captures in written order
            // and places each value into its declared field slot.
            fields.iter().map(term).collect::<Result<Vec<_>>>()?
        }
        _ => return Err("ranges need a u32 or a direct two-u32 record result".into()),
    };
    if roots.len() != 1 {
        return Err("ranges require exactly one view".into());
    }
    let mut ranges = vec![];
    let mut visible = f.params.clone();
    let mut root = None;
    let mut left = 255usize;
    let mut budget = 0;
    let mut start_at = 0;
    for (at, stmt) in prefix.iter().enumerate() {
        match stmt {
            IrStmt::Let { dst, .. } => visible.push(*dst),
            IrStmt::Assign { .. } => (),
            IrStmt::ForCounted {
                iv,
                start,
                end: PureExpr::SliceLen { slice, .. },
                invariants,
                body,
                ..
            } => {
                if first(start).is_err()
                    || !invariants.is_empty()
                    || root.replace(*slice).is_some_and(|id| id != *slice)
                {
                    return Err(
                        "ranges need full ranges over the same view without extra invariants"
                            .into(),
                    );
                }
                let number = ranges.len() + 1;
                let cuts = entry
                    .iterations
                    .iter()
                    .filter(|c| c.range.unwrap_or(1) == number)
                    .collect::<Vec<_>>();
                if cuts.is_empty() {
                    return Err(format!("missing iterate for range {number}"));
                }
                let (_, table) = points(f, &visible, &cuts, roots, output, false)?;
                let setup = &prefix[start_at..at];
                budget += expanded(setup, expanded(body, 1)?)?;
                left = left
                    .checked_sub(1)
                    .ok_or("entry exceeds 256 K statements")?;
                let setup = stmts(setup, &mut left, None)?;
                let body = stmts(body, &mut left, Some(iv.0))?;
                ranges.push(format!(
                    "⟨{setup}, {}, {body}, [{}]⟩",
                    iv.0,
                    table.join(", ")
                ));
                start_at = at + 1;
            }
            _ => return Err("ranges need scalar bindings between full counted loops".into()),
        }
    }
    let root = root.ok_or("missing counted range")?;
    if entry
        .iterations
        .iter()
        .any(|c| c.range.unwrap_or(1) > ranges.len())
    {
        return Err("iterate names a nonexistent source range".into());
    }
    let mut policy = "def markJumps := false\ndef assess := Ranges.validates\ndef forDiagnosis (g : Blocks.Network) := some g\n".to_owned();
    if let Some((view, number)) = &entry.commute {
        let requested = f
            .params
            .iter()
            .find(|i| f.locals[i.0 as usize].name == *view)
            .ok_or("commute needs the one edit parameter and an existing range")?;
        if *requested != root
            || !matches!(
                f.locals[requested.0 as usize].ty,
                Ty::Slice { writable: true, .. }
            )
            || *number > ranges.len()
        {
            return Err("commute needs the one edit parameter and an existing range".into());
        }
        policy = format!(
            concat!(
                "def scope := Commute.forRange params rootView {} {} ranges\n",
                "def markJumps := true\ndef assess := Commute.accepts scope\n",
                "def forDiagnosis (g : Blocks.Network) := scope.map fun s => s.graph g\n"
            ),
            requested.0, number
        );
    }
    let post = &prefix[start_at..];
    if budget + post.len() > 1024 {
        return Err("ranges exceed 1024 expanded K steps".into());
    }
    Ok(format!(
        "def params : List Param := [{}]\ndef rootView : Nat := {}\ndef ranges : List Ranges.Range := [{}]\ndef epilogue : List Stmt := {}\ndef results : List Term := [{}]\n{policy}",
        args.join(", "),
        root.0,
        ranges.join(", "),
        stmts(post, &mut left, None)?,
        results.join(", ")
    ))
}
