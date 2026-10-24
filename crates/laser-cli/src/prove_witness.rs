//! Concrete non-vacuity checks, independent of proof search.
//! @ref LLP 0002.000#p4-obligations-are-generated-modular-over-a-shallow-pure-embedding-and-composed-honestly — conditional evidence needs inhabited premises
use super::*;

// Read only the generator's explicit binders. Unknown shapes fail closed.
fn binders(statement: &str) -> Option<Vec<(&str, &str)>> {
    let Some(mut rest) = statement.strip_prefix('∀') else {
        return Some(vec![]);
    };
    let mut result = Vec::new();
    loop {
        rest = rest.trim_start();
        if rest.starts_with(',') {
            return Some(result);
        }
        if !rest.starts_with('(') {
            return None;
        }
        let mut depth = 0;
        let mut end = None;
        for (i, c) in rest.char_indices() {
            match c {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(i);
                        break;
                    }
                }
                _ => (),
            }
        }
        let end = end?;
        result.push(rest[1..end].split_once(" : ")?);
        rest = &rest[end + 1..];
    }
}

pub(super) fn introductions(statement: &str) -> String {
    let names = binders(statement)
        .unwrap_or_default()
        .into_iter()
        .map(|b| b.0)
        .collect::<Vec<_>>();
    if names.is_empty() {
        "intros".into()
    } else {
        format!("intro {}", names.join(" "))
    }
}

pub(super) fn check(
    root: &Path,
    name: &str,
    g: &Goal,
    import: &str,
    _elaborated: &str,
) -> Result<(bool, Option<String>, Vec<Json>), String> {
    // A declarative alias can hide quantifiers. Until sidecars carry a typed
    // witness schema, do not mistake a printed constant for zero hypotheses.
    if g.prelude.is_some() {
        return Ok((false, None, vec![]));
    }
    let Some(bs) = binders(g.statement.as_deref().unwrap_or("")) else {
        return Ok((false, None, vec![]));
    };
    let mut vars = Vec::new();
    let mut hypotheses = Vec::new();
    for &(id, ty) in &bs {
        if id.starts_with("h_") {
            hypotheses.push(ty);
        } else if id.starts_with('v')
            && id[1..].parse::<u32>().is_ok()
            && matches!(ty, "Int" | "Bool" | "List Value")
        {
            vars.push((id, ty));
        } else if !matches!((id, ty), ("fuel", "Nat") | ("s" | "mid", "Store")) {
            // Transition witnesses with arbitrary outcomes/prefixes need a
            // trace relation. No success may bypass this missing check.
            return Ok((false, None, vec![]));
        }
    }
    let mut attempts = Vec::new();
    let candidates = 3usize.pow(vars.len().min(4) as u32);
    for candidate in 0..candidates {
        let mut code = "let fuel : Nat := 1000;\n".to_string();
        let mut env = Vec::new();
        let mut cells = Vec::new();
        let mut places = Vec::new();
        let mut choices = candidate;
        for (i, &(id, ty)) in vars.iter().enumerate() {
            let choice = choices % 3;
            choices /= 3;
            let value = match ty {
                "Int" => ["0", "1", "7"][choice],
                "Bool" => ["false", "true", "false"][choice],
                _ => ["[]", "[.int .u8 0]", "List.replicate 8 (.int .u8 0)"][choice],
            };
            code.push_str(&format!("let {id} : {ty} := {value};\n"));
            let cell = if ty == "Int" {
                let entry = hypotheses
                    .iter()
                    .find(|h| h.contains(&format!("Shallow.read {}", &id[1..])));
                let Some(kind) = entry
                    .and_then(|h| h.split_once("(.int ."))
                    .and_then(|(_, h)| h.split_once(' '))
                    .map(|v| v.0)
                else {
                    return Ok((false, None, attempts));
                };
                format!(".int .{kind} {id}")
            } else if ty == "Bool" {
                format!(".bool {id}")
            } else {
                format!(".list {id}")
            };
            env.push(format!("({}, ⟨{i}, [], false⟩)", &id[1..]));
            cells.push(cell);
            places.push(format!("⟨{i}, [], false⟩"));
        }
        code.push_str(&format!(
            "let s : Store := {{ env := [{}], cells := #[{}] }};\n",
            env.join(", "),
            cells.join(", ")
        ));
        if bs.iter().any(|&(n, _)| n == "mid") {
            code.push_str("let mid : Store := s;\n");
        }
        code.push_str(
            &hypotheses
                .iter()
                .map(|p| format!("({p}) ∧ "))
                .collect::<String>(),
        );
        code.push_str("True");
        let file = root.join(format!("{name}-witness.lean"));
        // This proves only the frame of this concrete witness. It does not
        // establish the open frame premise at a reachable source program point.
        let frame_proof = if vars.is_empty() {
            "exact ⟨[], rfl, by simp, by decide, by simp⟩".into()
        } else {
            let cases = vec!["⟨rfl, rfl⟩"; vars.len()].join(" | ");
            format!(
                "refine ⟨[{}], rfl, ?_, by decide, by simp⟩; intro id p hp; simp only [List.zip_cons_cons, List.zip_nil_right, List.mem_cons, List.not_mem_nil, or_false, Prod.mk.injEq] at hp; rcases hp with {cases} <;> rfl",
                places.join(", ")
            )
        };
        let source = format!(
            "import {import}\nopen Laser\nset_option maxRecDepth 10000\nset_option maxHeartbeats 200000\ntheorem hypotheses_witnessed :\n{code} := by\n  dsimp only\n  repeat' apply And.intro\n  all_goals (first | rfl | decide | simp [Shallow.bytesTyped, Shallow.inBounds, IntKind.bounds] | ({frame_proof}))\n"
        );
        write(&file, &source)?;
        let a = run(root, &file, &[], &root.join(format!("{name}-witness.log")))?;
        let ok = a.ok;
        attempts.push(attempt_record("hypotheses-witness", &a));
        if ok {
            return Ok((true, Some(code), attempts));
        }
    }
    Ok((false, None, attempts))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn witnesses_certify_real_reads_and_reject_contradictory_hypotheses() {
        crate::lean::test_prelude();
        let root = fresh().unwrap();
        let span = laser_core::Span {
            file: laser_core::FileId(0),
            start: 0,
            end: 0,
        };
        let mut g = goals::goal("witness", "trap-site", span, Some(
            "∀ (fuel : Nat) (s : Store) (v0 : Int) (h_type_0 : Shallow.inBounds .size v0) (h_entry_0 : Shallow.returns (Shallow.read 0) s (.int .size v0)) (mid : Store) (h_condition : (Shallow.bin .lt (Shallow.read 0) (Shallow.lit (.int .size 1))).run.run s = (.ok (.bool true), mid)), True".into()), "test");
        let (ok, witness, attempts) = check(&root, "Inhabited", &g, "Laser", "").unwrap();
        assert!(ok && witness.is_some(), "{}", attempts.len());
        g.statement = Some("∀ (s : Store) (v0 : Int) (v1 : Int) (h_type_0 : Shallow.inBounds .size v0) (h_entry_0 : Shallow.returns (Shallow.read 0) s (.int .size v0)) (h_type_1 : Shallow.inBounds .size v1) (h_entry_1 : Shallow.returns (Shallow.read 1) s (.int .size v1)) (h_frame : Shallow.frame [0, 1] s), True".into());
        assert!(check(&root, "Framed", &g, "Laser", "").unwrap().0);
        g.statement = Some("∀ (s : Store) (v0 : Int) (h_entry_0 : Shallow.returns (Shallow.read 0) s (.int .size v0)) (h_frame : Shallow.frame [0, 0] s), True".into());
        assert!(!check(&root, "AliasedFrame", &g, "Laser", "").unwrap().0);
        g.statement = Some("∀ (s : Store) (h_false : False), True".into());
        assert!(!check(&root, "Empty", &g, "Laser", "").unwrap().0);
        g.statement = Some("∀ (s : Store) (after : Store) (h_prefix : s = after), True".into());
        assert!(!check(&root, "OpenTransition", &g, "Laser", "").unwrap().0);
        g.prelude = Some("def goal : Prop := ∀ h : False, False".into());
        assert!(
            !check(&root, "External", &g, "Laser", "∀ h : False, False")
                .unwrap()
                .0
        );
        assert!(
            !check(&root, "HiddenExternal", &g, "Laser", "vacuousAlias")
                .unwrap()
                .0
        );
    }
    #[test]
    fn binder_parser_preserves_nested_hypotheses() {
        let bs = binders(
            "∀ (s : Store) (h_condition : (f (g s)).run.run s = (.ok (.bool true), s)), True",
        )
        .unwrap();
        assert_eq!(bs.len(), 2);
        assert_eq!(bs[1].0, "h_condition");
        assert!(binders("∀ s, True").is_none());
    }
}
