import Validator.Showcase.LexerLeaf.Scanners.TemplateActions

/-!
[inferred] Successful modeled reads and writes expose real declared scalar values.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — call argument and destination certificates.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
variable {a : EntryInput} {c t : Config} {env env' : Env}

theorem read64_ok (h : templateRead64 env name = .ok value) : Symbolic.read env name = .ok (.bits .w64 value) := by
  rcases bind_ok.mp h with ⟨v,hv,h⟩
  cases v with
  | bits w bits => cases w <;> simp_all [Pure.pure,Except.pure]
  | _ => contradiction

theorem read32_ok (h : templateRead32 env name = .ok value) : Symbolic.read env name = .ok (.bits .w32 value) := by
  rcases bind_ok.mp h with ⟨v,hv,h⟩
  cases v with
  | bits w bits => cases w <;> simp_all [Pure.pure,Except.pure]
  | _ => contradiction

theorem read_binding (h : c.frame.read c.state name = .ok value) : ∃ b, c.frame.binding name = .ok b := by
  unfold Frame.read at h
  cases hb : c.frame.binding name with
  | error msg => simp [hb,Bind.bind,Except.bind] at h
  | ok b => exact ⟨b,rfl⟩

theorem template_put_ok (h : templatePut env dst value = .ok env') :
    ∃ decl, LaserFragment.fn_947.locals.find? (·.name == dst) = some decl ∧
      dst ∉ templateProtected ∧ decl.ty.accepts value = true ∧ env' = (dst,value)::env := by
  rcases bind_ok.mp h with ⟨decl,hd,h⟩
  have hdecl : LaserFragment.fn_947.locals.find? (·.name == dst) = some decl := by
    cases he : LaserFragment.fn_947.locals.find? (·.name == dst) <;> simp_all [Option.toExcept]
  split at h
  next bad => contradiction
  next good =>
    split at h
    next ht =>
      simp only [Pure.pure,Except.pure,Except.ok.injEq] at h
      exact ⟨decl,hdecl,good,ht,h.symm⟩
    next bad => contradiction

theorem symbolic_read_member (h : Symbolic.read env name = .ok value) : name ∈ env.map Prod.fst := by
  unfold Symbolic.read at h
  cases he : env.find? (·.1 == name) with
  | none => simp [he,Option.toExcept] at h
  | some pair =>
    have hn : pair.1 = name := of_decide_eq_true (@List.find?_some (Name × Value) (fun x => x.1 == name) pair env he)
    exact hn ▸ List.mem_map.mpr ⟨pair,List.mem_of_find?_eq_some he,rfl⟩

theorem agrees_of_protected_reads (agree : Agrees c.frame c.state env) (frame : t.frame = c.frame)
    (reads : ∀ name ∈ env.map Prod.fst, c.frame.read t.state name = c.frame.read c.state name) :
    Agrees t.frame t.state env := by
  intro name value hr
  rw [frame,reads name (symbolic_read_member hr)]
  exact agree name value hr

#print axioms template_put_ok
end Validator.Showcase.FragmentV1.Lexer.Scanners
