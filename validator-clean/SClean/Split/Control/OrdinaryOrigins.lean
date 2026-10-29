import SClean.Split.Control.Origins
import SClean.Split.Control.Ordinary

/-!
[inferred] Ordinary data instructions preserve the origin domain. Direct
saved-LR copies use their separate rules; a private dead data store cannot
overwrite a checked link cell.
-- @ref LLP 0002.003#34-producers — preserve actual saved-link meanings through ordinary forwarding rows.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Links.proposal SPromote.Context.proposal SPromote.Target.bundle bundle

theorem scalar_supported (instruction : Arm64.Instr) (values next : Nat → Term)
    (checked : Symbolic.executeScalar instruction values = some next) : SPromote.PureSound.supported instruction = true := by
  unfold Symbolic.executeScalar at checked
  cases instruction <;> simp only [Scalar.compile] at checked <;> first | contradiction | rfl

theorem pure_effect (instruction : Arm64.Instr) (supported : SPromote.PureSound.supported instruction = true) :
    ∃ summary, SPromote.Static.effects instruction = some summary := by
  cases computed : SPromote.Static.effects instruction with
  | some summary => exact ⟨summary,rfl⟩
  | none => cases instruction <;> simp [SPromote.PureSound.supported,SPromote.Static.effects] at supported computed

theorem ordinary_origin (origins : Nat → Addr) (frame : Addr) (facts : Links.Facts) (row : Demand.Row)
    (instruction : Arm64.Instr) (values next : Nat → Term) (state : Arm64.State)
    (base : state.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (names : facts.known.all (fun pair => SPromote.OriginShape.allowed pair.1) = true)
    (holds : LinksSound.Holds origins frame facts state) (form : Links.ordinary instruction = true)
    (pureForm : PureForms.check instruction = true)
    (checked : Symbolic.ordinary instruction values = some next) :
    (∀ q, Links.after facts row instruction q = SPromote.Abstract.lookup q facts.known) ∧
      LinksSound.Holds origins frame facts (Arm64.exec instruction state) := by
  unfold Symbolic.ordinary at checked
  split at checked
  · rename_i load rt offset
    split at checked
    · rename_i eligible
      let register : Fin 31 := ⟨rt.toNat,eligible.2.2⟩
      let slot : Fin 3238 := ⟨offset.toNat/8,by have := eligible.2.1; omega⟩
      have numeric : 8*slot.val = offset.toNat := by dsimp [slot]; have := eligible.1; omega
      have offsetEq : BitVec.ofNat 64 (8*slot.val) = offset := by rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
      have registerEq : Recipe.reg register = rt := by apply BitVec.eq_of_toNat_eq; rw [Recipe.reg_toNat]
      change ((rt.toNat != 30) && !Links.proposal.links.contains offset.toNat) = true at form
      simp only [Bool.and_eq_true,Bool.not_eq_true'] at form
      have ordinary : register.val ≠ 30 := bne_iff_ne.mp form.1
      have notLink : offset.toNat ∉ SPromote.Context.links := by
        rw [←ClassifiedOrigins.link_offsets]
        intro member
        have present := List.contains_iff_mem.mpr member
        rw [present] at form
        exact Bool.noConfusion form.2
      refine ⟨?_,?_⟩
      · intro q
        rw [←registerEq,LinksSound.after]
        exact SPromote.PrivateOrigins.ordinary_after facts (LinksSound.row row) load register offset ordinary q
      · cases load with
        | true =>
          have result := SPromote.PrivateOrigins.copy origins frame facts state (.load register slot) base nowrap names
            (SPromote.PrivateOrigins.physical_unprotected register ordinary) holds
          change LinksSound.Holds origins frame facts
            (Arm64.exec (.memory true .x (Recipe.reg register) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) state) at result
          rw [registerEq,offsetEq] at result
          exact result
        | false =>
          have unprotected : SPromote.OriginShape.allowed (100000+8*slot.val) = false := by
            have different : 100000+offset.toNat ≠ 30 := by omega
            simp [SPromote.OriginShape.allowed,numeric,notLink,different]
          have result := SPromote.PrivateOrigins.copy origins frame facts state (.store register slot) base nowrap names unprotected holds
          change LinksSound.Holds origins frame facts
            (Arm64.exec (.memory false .x (Recipe.reg register) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) state) at result
          rw [registerEq,offsetEq] at result
          exact result
    · contradiction
  · have supported := scalar_supported instruction values next checked
    obtain ⟨summary,effect⟩ := pure_effect instruction supported
    have compiled := checked
    unfold Symbolic.executeScalar at compiled
    cases actionEq : Scalar.compile instruction values with
    | none => simp only [actionEq] at compiled; contradiction
    | some action =>
      have noLink := (PureForms.no_link instruction values action summary actionEq effect pureForm).2
      refine ⟨?_,SPromote.OriginMachine.pure_unchanged origins frame facts instruction summary state supported effect noLink names holds⟩
      intro q
      rw [LinksSound.after]
      exact SPromote.OriginMachine.pure_after facts (LinksSound.row row) instruction supported q

theorem ordinary_pair_origins (run : Run) (context index : Nat) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (heap : Heap run sources target) (origins : Origins run context index sources target)
    (row : Demand.Row) (instruction : Arm64.Instr) (targetInstruction : Option Arm64.Instr) (values next : Symbolic.Pair)
    (names : (Links.atRow context index).known.all (fun pair => SPromote.OriginShape.allowed pair.1) = true)
    (sourceForm : Links.ordinary instruction = true) (targetForm : ∀ candidate ∈ targetInstruction.toList, Links.ordinary candidate = true)
    (sourcePure : PureForms.check instruction = true) (targetPure : ∀ candidate ∈ targetInstruction.toList, PureForms.check candidate = true)
    (checked : Symbolic.pairedOrdinary instruction targetInstruction values = some next) :
    AfterOrigins run (Links.atRow context index) row instruction
      (fun placement => Word.exec instruction (sources placement)) (optional targetInstruction target) := by
  unfold Symbolic.pairedOrdinary at checked
  cases left : Symbolic.ordinary instruction values.source with
  | none => simp only [left,Bind.bind,Option.bind] at checked; contradiction
  | some leftValues =>
    cases right : Symbolic.optional targetInstruction values.target with
    | none => simp only [left,right,Bind.bind,Option.bind] at checked; contradiction
    | some rightValues =>
      have nowrap := run.entry.frameNoWrap
      change run.a.frames.toNat+25904 ≤ 2^64 at nowrap
      have sourceFact := fun placement => ordinary_origin _ run.a.frames (Links.atRow context index) row instruction values.source leftValues
        (sources placement).machine (heap.sourceBase placement) nowrap names (origins.source placement) sourceForm sourcePure left
      refine ⟨?_,?_⟩
      · intro placement q tag known
        rw [(sourceFact placement).1 q] at known
        exact (sourceFact placement).2 q tag known
      · intro q tag known
        rw [(sourceFact ⟨run.base,run.space⟩).1 q] at known
        cases targetInstruction with
        | none => exact origins.target q tag known
        | some candidate =>
          exact (ordinary_origin _ run.a.frames (Links.atRow context index) row candidate values.target rightValues target.machine
            heap.targetBase nowrap names origins.target (targetForm candidate (List.mem_singleton_self _))
            (targetPure candidate (List.mem_singleton_self _)) right).2 q tag known

#print axioms ordinary_pair_origins
end SClean.Split.Control
