import S4Shape.Callee.MemoryAddress

-- @ref LLP 0002.003#118-s4-the-route — preserve typed bindings and rank signs while private cell identities differ.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
variable {q : Program} {fn : Function} {P : EntryInput → Config → Prop}
variable {writes : EntryInput → Config → Addr → Prop} {mutable : List Name}
variable {i : Invocation q fn fn P}

theorem binding_match {f g : Frame} {name : Name} {b : Binding} (shape : f.bindings.map (·.decl) = g.bindings.map (·.decl))
    (bound : f.binding name = .ok b) :
    ∃ e, g.binding name = .ok e ∧ e.decl = b.decl := by
  have same := congrArg (fun ds : List Local => ds.find? (·.name == name)) shape
  simp only [List.find?_map,Function.comp_def] at same
  cases hf : f.bindings.find? (·.decl.name == name) with
  | none => simp [Frame.binding,hf,Option.toExcept] at bound
  | some actual =>
    have actualEq : actual = b := by simpa [Frame.binding,hf,Option.toExcept] using bound
    subst actual
    cases hg : g.bindings.find? (·.decl.name == name) with
    | none => simp [hf,hg] at same
    | some e =>
      refine ⟨e,by simp [Frame.binding,hg,Option.toExcept],?_⟩
      simpa only [hf,hg,Option.map_some,Option.some.injEq] using same.symm

theorem Sync.binding_match (pair : Sync writes mutable i c d)
    (bound : c.frame.binding name = .ok b) :
    ∃ e, d.frame.binding name = .ok e ∧ e.decl = b.decl := by
  apply Callee.binding_match _ bound
  rw [pair.frozenEffect.1,pair.variantEffect.1,
    i.entries.frozenReady.2.2.1,i.entries.variantReady.2.2.1]

theorem rankSign_congr (shape : f.bindings.map (·.decl) = g.bindings.map (·.decl)) (expr : Expr) :
    rankSign f expr = rankSign g expr := by
  cases expr <;> try rfl
  case lit value => cases value <;> rfl
  case lane op args => cases op <;> rfl
  case «local» name =>
    cases hb : f.binding name with
    | ok b =>
      obtain ⟨e,he,decl⟩ := binding_match shape hb
      simp only [rankSign,hb,he,Bind.bind,Except.bind,decl]
    | error message =>
      have same := congrArg (fun ds : List Local => ds.find? (·.name == name)) shape
      simp only [List.find?_map,Function.comp_def] at same
      cases hf : f.bindings.find? (·.decl.name == name) with
      | some b => simp [Frame.binding,hf,Option.toExcept] at hb
      | none =>
        cases hg : g.bindings.find? (·.decl.name == name) with
        | some e => simp [hf,hg] at same
        | none => simp only [rankSign,Frame.binding,hf,hg]

theorem Sync.rankSign (pair : Sync writes mutable i c d) (expr : Expr) :
    rankSign c.frame expr = rankSign d.frame expr := by
  apply rankSign_congr
  rw [pair.frozenEffect.1,pair.variantEffect.1,
    i.entries.frozenReady.2.2.1,i.entries.variantReady.2.2.1]

#print axioms binding_match
#print axioms rankSign_congr
end S4Shape.Callee
