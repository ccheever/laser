import SDscan.Split.Quote.CallGraph.Data

/-! [inferred] Interpret each proposed LR and saved LR as an exact real
machine value, conditional on initialized private memory.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — context labels do not grant value facts.
-/
namespace SDscan.Split.Quote.CallGraph
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def value (run : Run 2) : Tag → Addr
  | .host => run.target.entry.machine.x 30
  | .point index => run.a.imageBase+BitVec.ofNat 64 (4*index)
def LRKnown (run : Run 2) (facts : Abs) (state : FragmentV1Machine.State) : Prop :=
  ∀ tag, facts.lr = some tag → state.machine.x 30 = value run tag
def HomesKnown (run : Run 2) (facts : Abs) (state : FragmentV1Machine.State) : Prop :=
  ∀ offset tag, (offset,tag) ∈ facts.homes → state.initialized (run.a.frames+BitVec.ofNat 64 offset) = true →
    state.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8 = value run tag
structure Meaning (run : Run 2) (facts : Abs) (state : FragmentV1Machine.State) : Prop where
  lr : LRKnown run facts state
  homes : HomesKnown run facts state

def Bounded (facts : Abs) : Prop := ∀ offset tag, (offset,tag) ∈ facts.homes → offset ∈ SPromote.Context.links

theorem lookup_member (facts : Abs) (offset : Nat) (tag : Tag) (found : home facts offset = some tag) :
    (offset,tag) ∈ facts.homes := by
  unfold home at found
  cases actual : facts.homes.find? (fun pair => pair.1 == offset) with
  | none => simp only [actual,Option.map_none] at found; contradiction
  | some pair =>
    have member := List.mem_of_find?_eq_some actual
    have numeric : pair.1 == offset := List.find?_some (p := fun pair : Nat × Tag => pair.1 == offset) actual
    have same : pair.1 = offset := beq_iff_eq.mp numeric
    have tagged : pair.2 = tag := by simpa only [actual,Option.map_some,Option.some.injEq] using found
    have equal : pair = (offset,tag) := Prod.ext same tagged
    rw [equal] at member
    exact member

theorem entails_sound (run : Run 2) (after wanted : Abs) (state : FragmentV1Machine.State)
    (checked : entails after wanted = true) (before : Meaning run after state) : Meaning run wanted state := by
  have parts := Bool.and_eq_true_iff.mp checked
  refine ⟨?_,?_⟩
  · intro tag known
    have actual : after.lr = some tag := by exact beq_iff_eq.mp (by simpa only [known] using parts.1)
    exact before.lr tag actual
  · intro offset tag member initialized
    have found : home after offset = some tag := beq_iff_eq.mp (List.all_eq_true.mp parts.2 (offset,tag) member)
    exact before.homes offset tag (lookup_member after offset tag found) initialized

theorem initial_meaning (run : Run 2) : Meaning run initial (sourceInitial run) := by
  refine ⟨?_,?_⟩
  · intro tag known
    have same : Tag.host = tag := by simpa [initial] using known
    subst tag
    change (sourceInitial run).machine.x 30 = run.target.entry.machine.x 30
    rw [run.entry.canonical]
    rfl
  · intro offset tag impossible
    simp [initial] at impossible

theorem homes_frame (run : Run 2) (facts : Abs) (state : FragmentV1Machine.State) (instruction : Instr)
    (bounded : Bounded facts) (before : HomesKnown run facts state)
    (outside : ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores instruction state.machine →
      SPromote.Scope.Outside run.a.frames SPromote.Context.links address bytes) :
    HomesKnown run facts (Word.exec instruction state) := by
  intro offset tag member initialized
  have framed := STune.Split.Control.link_slot_frame run.a.frames state instruction outside offset (bounded offset tag member)
  have first : (Word.exec instruction state).initialized (run.a.frames+BitVec.ofNat 64 offset) = state.initialized (run.a.frames+BitVec.ofNat 64 offset) := by
    simpa only [BitVec.add_zero] using (framed 0 (by decide)).2
  have known := before offset tag member (first.symm.trans initialized)
  have equal := Lower.readLE_congr (Word.exec instruction state).machine.mem state.machine.mem
    (run.a.frames+BitVec.ofNat 64 offset) 8 (fun byte small => (framed byte small).1)
  exact equal.trans known

end SDscan.Split.Quote.CallGraph
