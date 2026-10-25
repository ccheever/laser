import Validator.Showcase.LexerLeaf.Scanners.Common

/-!
[inferred] A normal checked call segment obtained solely from C1's `at` summary.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — callee summary reuse.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

variable {a : EntryInput} {c : Config} {i : BitVec 64} {readonly : List Name}

 theorem call_at (source : Source a c) (distinct : CellDistinct c.frame)
    (rank : 0 < callRank c.frame.function)
    (ranks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function)
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell)
    (fresh : ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none)
    (arg dst : Name) (ba bd : Binding) (site : Site)
    (harg : c.frame.binding arg = .ok ba) (hread : c.frame.read c.state arg = .ok (.bits .w64 i))
    (hdst : c.frame.binding dst = .ok bd) (htype : bd.decl.ty = .int .w8 .unsigned .machine)
    (unprotected : dst ∉ readonly) :
    ∃ t, Checked lexerS3 a (.call [dst] "at" [.buffer "b",.value (.local arg)] site) c .normal [] t ∧
      t.frame = c.frame ∧ AllocReadEffect readonly c.frame c.state t.state ∧
      c.frame.read t.state dst = .ok (u8 (if i.toNat < a.n+64 then byteAt a c.state.mem i.toNat else 0)) ∧
      (∀ name, name ≠ dst → c.frame.read t.state name = c.frame.read c.state name) := by
  let callee := atCallee a c dst i
  let value := u8 (if i.toNat < a.n+64 then byteAt a c.state.mem i.toNat else 0)
  let post : Assertion := fun resumed => ∃ last,
    Effect LaserFragment.fn_944 callee last (fun _ => False) ∧
    resumed = {state := last.state.setCell bd.cell value,frame := c.frame,todo := c.todo,callers := c.callers}
  have summary := with_pending_return
    (Simple.at a callee i LaserFragment.fn_944 (by rfl))
  have admitted : callee.frame.function = "at" ∧ Entry LaserFragment.fn_944 callee callee ∧
      Source a callee ∧ Inputs callee [("i@698",.bits .w64 i)] :=
    ⟨rfl,⟨rfl,at_ready fresh rank ranks⟩,at_source source,at_inputs a c dst i⟩
  obtain ⟨n,resumed,path,safe,immutable,hpost⟩ := call_summary_rule lexerS3 a c callee
    LaserFragment.fn_944 [dst] "at" [.buffer "b",.value (.local arg)] site _ _ post
    (at_prepare source rank ranks bounds arg dst ba bd harg hread hdst htype)
    summary admitted (Or.inl rfl) (immutable_refl _ _ _) (by
      intro vs last hlast
      rcases hlast with ⟨⟨rfl,effect⟩,pending⟩
      let resumed : Config :=
        {state := last.state.setCell bd.cell value,frame := c.frame,todo := c.todo,callers := c.callers}
      have ret : returnValues last [value] = .ok (.next resumed) := by
        simp [returnValues,effect.1,effect.2.1,callee,atCallee,atFrame,value,u8,
          assignValues,Frame.write,hdst,htype,Ty.accepts,
          show (Width.w8 == Width.w8) = true from rfl,
          Bind.bind,Except.bind,Pure.pure,Except.pure,resumed]
      exact ⟨resumed,step_pending_return pending ret,Or.inl rfl,
        immutable_refl _ _ _,last,effect,rfl⟩)
  obtain ⟨last,effect,rfl⟩ := hpost
  have cells : ∀ cell, cell < c.state.nextCell → last.state.cells cell = c.state.cells cell := by
    intro cell hc
    have outside : ∀ b ∈ callee.frame.bindings, b.cell ≠ cell := by
      intro b hb
      simp only [callee,atCallee,atFrame,List.mem_cons,List.mem_nil_iff,or_false] at hb
      rcases hb with rfl | rfl | rfl | rfl | rfl | rfl <;> dsimp <;> omega
    rw [effect.2.2.2.2.2.2.1 cell (by change cell < c.state.nextCell+6; omega) outside]
    simp [callee,atCallee,State.setCell,show cell ≠ c.state.nextCell from by omega]
  have reads : ∀ name, c.frame.read last.state name = c.frame.read c.state name :=
    read_old_cells bounds cells
  have allOther : ∀ name, name ≠ dst →
      c.frame.read (last.state.setCell bd.cell value) name = c.frame.read c.state name := by
    intro name hn
    exact (read_setCell_other distinct hdst hn).trans (reads name)
  have mem : last.state.mem = c.state.mem := by
    funext addr
    exact (effect.2.2.2.2.1 addr (by simp)).1
  have init : last.state.initialized = c.state.initialized := by
    funext addr
    exact (effect.2.2.2.2.1 addr (by simp)).2
  have grows : c.state.nextCell ≤ last.state.nextCell :=
    Nat.le_trans (by change c.state.nextCell ≤ c.state.nextCell+6; omega) effect.2.2.1
  refine ⟨_,⟨n,.normal path rfl rfl,safe,immutable⟩,rfl,?_,read_setCell_same hdst,allOther⟩
  refine ⟨grows,mem,init,?_,?_,?_,?_⟩
  · intro cell hc ho
    have ne := (ho bd (binding_member hdst)).symm
    simp only [State.setCell,ne,↓reduceIte]
    exact cells cell hc
  · intro name hn
    exact allOther name (by intro he; subst name; exact unprotected hn)
  · intro _ _ cell hc
    change last.state.nextCell ≤ cell at hc
    have hb : bd.cell < last.state.nextCell := Nat.lt_of_lt_of_le (bounds bd (binding_member hdst)) grows
    simp only [State.setCell]
    rw [if_neg (by omega)]
    exact effect.2.2.2.1 cell hc
  · obtain ⟨delta,hd,hr⟩ := effect.2.2.2.2.2.2.2.2
    refine ⟨delta,hd,?_⟩
    intro e he hw
    by_cases hn : e.bytes = 0
    · exact hn
    · exact False.elim (hr e he hw 0 (by omega))

#print axioms call_at
end Validator.Showcase.FragmentV1.Lexer.Scanners
