import Validator.Lower.FragmentV1.Paths

/-!
[inferred] Safe located paths compose without assuming a whole encoded run.
The four-exit wrapper retains normal/return/break/continue separately; a finite
loop derivation admits both normal and continue backedges and a scoped break.
Extraction from arbitrary IR run still needs a full continuation invariant.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — structured four-exit word composition.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1 FragmentV1Machine
namespace Word

/-- Existence of a finite instruction path, retaining local safety obligations. -/
def Segment (image : Image) (s t : FragmentV1Machine.State) : Prop :=
  ∃ instructions, t = execute instructions s ∧ Located image instructions s ∧ Safe instructions s

theorem Segment.refl (image : Image) (s : FragmentV1Machine.State) : Segment image s s :=
  ⟨[], rfl, trivial, trivial⟩

theorem Segment.trans {image : Image} {s t u : FragmentV1Machine.State}
    (h : Segment image s t) (g : Segment image t u) : Segment image s u := by
  obtain ⟨xs, rfl, hx, hs⟩ := h
  obtain ⟨ys, rfl, hy, ht⟩ := g
  exact ⟨xs++ys, (execute_append xs ys s).symm,
    (located_append image xs ys s).mpr ⟨hx,hy⟩, (safe_append xs ys s).mpr ⟨hs,ht⟩⟩

theorem Segment.entry {image : Image} {s t : FragmentV1Machine.State}
    (h : Segment image s t) : t.entry = s.entry := by
  obtain ⟨xs, rfl, _⟩ := h
  exact execute_entry xs s

/-- Source prefixes and word prefixes have independent finite fuel counts. -/
def SimulationPath (p : Program) (image : Image) (ir₀ ir₁ : Config)
    (s t : FragmentV1Machine.State) : Prop :=
  (∃ n, Steps p n ir₀ ir₁) ∧ Segment image s t

theorem SimulationPath.refl (p : Program) (image : Image) (ir : Config)
    (s : FragmentV1Machine.State) : SimulationPath p image ir ir s s :=
  ⟨⟨0, .refl ir⟩, Segment.refl image s⟩

theorem SimulationPath.trans {p : Program} {image : Image} {ir₀ ir₁ ir₂ : Config}
    {s t u : FragmentV1Machine.State} (h : SimulationPath p image ir₀ ir₁ s t)
    (g : SimulationPath p image ir₁ ir₂ t u) : SimulationPath p image ir₀ ir₂ s u := by
  obtain ⟨⟨n, hn⟩, hm⟩ := h
  obtain ⟨⟨k, hk⟩, gm⟩ := g
  exact ⟨⟨n+k, hn.trans hk⟩, hm.trans gm⟩

def FourExit (image : Image) (a : EntryInput) (code : CodeBoundary)
    (exit_ : ControlExit) (s t : FragmentV1Machine.State) : Prop :=
  Segment image s t ∧ s.machine.pc = a.imageBase+BitVec.ofNat 64 code.startByte ∧
    t.machine.pc = a.imageBase+BitVec.ofNat 64 (code.exit exit_)

/-- All four exits of the second block are retained; only normal first exits
flow into the second block. The parent boundary comes from the certificate. -/
theorem FourExit.sequence (image : Image) (a : EntryInput) (first second parent : CodeBoundary)
    (exit_ : ControlExit) (s t u : FragmentV1Machine.State)
    (hstart : parent.startByte = first.startByte) (hexit : parent.exit exit_ = second.exit exit_)
    (h : FourExit image a first .normal s t) (g : FourExit image a second exit_ t u) :
    FourExit image a parent exit_ s u :=
  ⟨h.1.trans g.1, hstart ▸ h.2.1, hexit ▸ g.2.2⟩

/-- An early exit bypasses the second statement, including all its effects. -/
theorem FourExit.early (image : Image) (a : EntryInput) (child parent : CodeBoundary)
    (exit_ : ControlExit) (s t : FragmentV1Machine.State)
    (hstart : parent.startByte = child.startByte) (hexit : parent.exit exit_ = child.exit exit_)
    (h : FourExit image a child exit_ s t) : FourExit image a parent exit_ s t :=
  ⟨h.1, hstart ▸ h.2.1, hexit ▸ h.2.2⟩

/-- Prep, a chosen conditional edge, and the chosen arm may each have a
separate word count. The unchosen arm contributes no dynamic path. -/
theorem branch_composition {image : Image} {s prep arm final : FragmentV1Machine.State}
    (hprep : Segment image s prep) (htest : Segment image prep arm)
    (hbody : Segment image arm final) : Segment image s final :=
  hprep.trans (htest.trans hbody)

/-- A finite derivation covers every structured loop outcome. Backedges are
explicit; an inner loop's break is handled before its enclosing derivation. -/
inductive LoopPath (image : Image) (header : FragmentV1Machine.State → Prop)
    (done_ returned : FragmentV1Machine.State → Prop) :
    FragmentV1Machine.State → ControlExit → FragmentV1Machine.State → Prop where
  | testFalse (entry : header s) (path : Segment image s t) (post : done_ t) :
      LoopPath image header done_ returned s .normal t
  | returned (entry : header s) (path : Segment image s t) (post : returned t) :
      LoopPath image header done_ returned s .returned t
  | breakLoop (entry : header s) (path : Segment image s t) (post : done_ t) :
      LoopPath image header done_ returned s .normal t
  | next (entry : header s) (bodyExit : ControlExit)
      (mode : bodyExit = .normal ∨ bodyExit = .continueLoop)
      (iteration : Segment image s nextHeader)
      (rest : LoopPath image header done_ returned nextHeader exit_ t) :
      LoopPath image header done_ returned s exit_ t

theorem LoopPath.path {image : Image} {header done_ returned : FragmentV1Machine.State → Prop}
    {s t : FragmentV1Machine.State} {exit_ : ControlExit}
    (h : LoopPath image header done_ returned s exit_ t) : Segment image s t := by
  induction h with
  | testFalse _ path _ | returned _ path _ | breakLoop _ path _ => exact path
  | next _ _ _ path _ ih => exact path.trans ih

theorem LoopPath.post {image : Image} {header done_ returned : FragmentV1Machine.State → Prop}
    {s t : FragmentV1Machine.State} {exit_ : ControlExit}
    (h : LoopPath image header done_ returned s exit_ t) :
    (exit_ = .normal ∧ done_ t) ∨ (exit_ = .returned ∧ returned t) := by
  induction h with
  | testFalse _ _ post | breakLoop _ _ post => exact Or.inl ⟨rfl,post⟩
  | returned _ _ post => exact Or.inr ⟨rfl,post⟩
  | next _ _ _ _ _ ih => exact ih

/-- Positive source/word prefix composition includes zero-word transitions. -/
theorem erased_prefix (p : Program) (image : Image) (c t : Config)
    (s : FragmentV1Machine.State) (hs : step p c = .next t) :
    SimulationPath p image c t s s := ⟨⟨1, Steps.single hs⟩, Segment.refl image s⟩

#print axioms Segment.trans
#print axioms SimulationPath.trans
#print axioms FourExit.sequence
#print axioms LoopPath.path
end Word
end Validator.Lower.FragmentV1
