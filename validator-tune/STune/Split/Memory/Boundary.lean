import STune.Split.Memory.ScalarMeaning

/-!
[inferred] A block boundary shares only demanded ordinary locations and the
checked Boolean/NZCV claims. Inside a block each side retains meanings for
all ordinary registers, including values dead on the other side.
-- @ref LLP 0002.003#34-producers — initialize actual local interpretations from checked incoming claims.
-/
namespace STune.Split.Memory.Boundary
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions SClean.Interpretation Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def Meaning (frame base : Addr) (values : ScalarReplay.Pair) (source target : Arm64.State) : Prop :=
  ∃ environment : Environment, environment ⟨3,0,0⟩ = base ∧
    ScalarMeaning.Represents values.source environment frame source ∧
    ScalarMeaning.Represents values.target environment frame target

def Incoming (frame : Addr) (block : Block) (source target : Arm64.State) : Prop :=
  (block.flagsEqual = true → SClean.Interpretation.view frame source 32 = SClean.Interpretation.view frame target 32) ∧
  ∀ claim ∈ block.claims, SClean.Interpretation.view frame source claim.1 =
    Operation.eval (.select .x64 .csinc (BitVec.ofNat 4 claim.2)) 0 0 0
      (SClean.Interpretation.view frame target 32)

def Shared (frame : Addr) (index : Nat) (source target : Arm64.State) : Prop :=
  ∀ q, ScalarMeaning.Data q → q ≠ 32 → q ∈ (ScalarReplay.site index).source →
    q ∈ (ScalarReplay.site index).target →
    SClean.Interpretation.view frame source q = SClean.Interpretation.view frame target q

theorem initial (frame base : Addr) (block : Block) (source target : Arm64.State)
    (shared : Shared frame block.start source target) (stack : source.sp = target.sp)
    (incoming : Incoming frame block source target) :
    Meaning frame base (ScalarReplay.initial block) source target := by
  let environment := SClean.ValueInterpretation.initialEnvironment frame base base source target
  let flags := if block.flagsEqual then SClean.Symbolic.atom 0 0 32 else SClean.Symbolic.atom 1 0 32
  have flagsEval : flags.eval environment = SClean.Interpretation.view frame target 32 := by
    cases equal : block.flagsEqual with
    | false => simp only [flags,equal,Bool.false_eq_true,↓reduceIte]; rfl
    | true =>
      have same := incoming.1 equal
      simp only [flags,equal,↓reduceIte]
      change SClean.Interpretation.view frame source 32 = SClean.Interpretation.view frame target 32
      exact same
  have left : ScalarMeaning.Represents (ScalarReplay.initial block).source environment frame source := by
    intro q member allowed
    by_cases isFlags : q = 32
    · subst q
      rfl
    · simp only [ScalarReplay.initial,isFlags,↓reduceIte]
      cases found : block.claims.find? (fun claim => claim.1 == q) with
      | none => rfl
      | some claim =>
        have present := List.mem_of_find?_eq_some found
        have hit : claim.1 = q := beq_iff_eq.mp
          (@List.find?_some (Nat × Nat) (fun candidate => candidate.1 == q) claim block.claims found)
        have actual := incoming.2 claim present
        rw [hit] at actual
        change (Symbolic.norm (.select .x64 .csinc (BitVec.ofNat 4 claim.2)) zero zero zero flags).eval environment = _
        rw [Symbolic.norm,Term.normalize_eval,apply_eval]
        simp only [zero,Term.eval,flagsEval]
        exact actual.symm
  refine ⟨environment,rfl,left,?_⟩
  intro q member allowed
  have notLink : q ≠ 30 := by rcases member with h | rfl | rfl <;> omega
  by_cases isFlags : q = 32
  · subst q
    exact flagsEval
  · by_cases common : q = 30 ∨ q = 33 ∨ (q ∈ (ScalarReplay.site block.start).source ∧ q ∈ (ScalarReplay.site block.start).target)
    · have same : SClean.Interpretation.view frame source q = SClean.Interpretation.view frame target q := by
        rcases common with lr | sp | live
        · exact False.elim (notLink lr)
        · subst q
          exact stack
        · exact shared q member isFlags live.1 live.2
      have before := left q member allowed
      simpa only [ScalarReplay.initial,isFlags,↓reduceIte,common] using before.trans same
    · simp only [ScalarReplay.initial,isFlags,↓reduceIte,common]
      rfl

theorem snapshot (frame base : Addr) (values : ScalarReplay.Pair) (source target : Arm64.State)
    (meaning : Meaning frame base values source target) :
    Meaning frame base (ScalarReplay.interpret (ScalarReplay.snapshot values)) source target := by
  obtain ⟨environment,bases,left,right⟩ := meaning
  exact ⟨environment,bases,ScalarMeaning.snapshot_source values environment frame source left,
    ScalarMeaning.snapshot_target values environment frame target right⟩

theorem data_valid (q : Nat) (member : ScalarMeaning.Data q) : SClean.Interpretation.valid q = true := by
  rcases member with physical | rfl | rfl
  · simp [SClean.Interpretation.valid,SPromote.WordView.valid,physical.1]
  · decide +kernel
  · decide +kernel

theorem output (frame base : Addr) (block next : Block) (values : ScalarReplay.Pair) (source target : Arm64.State)
    (meaning : Meaning frame base values source target)
    (checked : ScalarReplay.output block values = true)
    (member : next.start ∈ (ScalarReplay.site (block.stop-1)).next)
    (found : proposal.blocks.find? (fun candidate => candidate.start == next.start) = some next)
    (claims : ∀ claim ∈ next.claims, ScalarMeaning.Data claim.1) :
    Shared frame next.start source target ∧ Incoming frame next source target := by
  obtain ⟨environment,bases,left,right⟩ := meaning
  have raw := List.all_eq_true.mp checked next.start member
  simp only [found,Bool.and_eq_true] at raw
  have incoming := raw.2
  simp only [ScalarReplay.incoming,Bool.and_eq_true] at incoming
  refine ⟨?_,?_,?_⟩
  · intro q data notFlags sourceMember targetMember
    have included : q ∈ (ScalarReplay.site next.start).source.filter (fun q => q ≠ 32 ∧ q ∈ (ScalarReplay.site next.start).target) := by
      simp only [List.mem_filter,decide_eq_true_eq]
      exact ⟨sourceMember,notFlags,targetMember⟩
    have terms : values.source q = values.target q := of_decide_eq_true (List.all_eq_true.mp raw.1 q included)
    exact (left q data (data_valid q data)).symm.trans
      ((congrArg (fun term => term.eval environment) terms).trans (right q data (data_valid q data)))
  · intro equal
    have terms : values.source 32 = values.target 32 := by
      simpa only [equal,Bool.not_true,Bool.false_or,decide_eq_true_eq] using incoming.1
    have flagData : ScalarMeaning.Data 32 := by simp [ScalarMeaning.Data]
    exact (left 32 flagData (by decide +kernel)).symm.trans
      ((congrArg (fun term => term.eval environment) terms).trans (right 32 flagData (by decide +kernel)))
  · intro claim present
    have terms : values.source claim.1 = Symbolic.norm (.select .x64 .csinc (BitVec.ofNat 4 claim.2))
        zero zero zero (values.target 32) := of_decide_eq_true (List.all_eq_true.mp incoming.2 claim present)
    have data := claims claim present
    have sourceValue := left claim.1 data (data_valid claim.1 data)
    have targetValue := right 32 (by simp [ScalarMeaning.Data]) (by decide +kernel)
    rw [←sourceValue,terms]
    simp only [Symbolic.norm,Term.normalize_eval,apply_eval,zero,Term.eval,targetValue]

#print axioms initial
#print axioms snapshot
end STune.Split.Memory.Boundary
