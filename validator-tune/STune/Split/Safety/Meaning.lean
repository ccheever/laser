import STune.Split.Safety.Access
import STune.Split.Safety.Replay
import SClean.StackRows

/-!
[inferred] Interpret only demanded scalar locations. The generic scalar ISA
theorem is completed with actual dead inputs by the existing dependency
proof; address interpretation needs just its explicitly declared operands.
-- @ref LLP 0002.003#34-producers — connect local checked terms to actual data operands.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

abbrev Meaning (live : List Nat) (values : Nat → Term) (environment : Variable → Addr)
    (frame : Addr) (state : Arm64.State) :=
  SClean.Interpretation.Represents (fun q => q ∈ live ∨ q = 33) values environment frame state

theorem meaning_read (live : List Nat) (values : Nat → Term) (environment : Variable → Addr)
    (frame : Addr) (state : Arm64.State) (holds : Meaning live values environment frame state)
    (register : Reg) (stack : Bool)
    (needed : ∀ q ∈ SPromote.Static.register register, q ∈ live) :
    (read values register stack).eval environment = state.readX register stack := by
  unfold SClean.Expressions.read Arm64.State.readX
  by_cases physical : register.toNat < 31
  · simp only [physical,↓reduceIte,↓reduceDIte]
    have value := holds register.toNat (Or.inl (needed _ (by simp [SPromote.Static.register,physical])))
      (by simp [SClean.Interpretation.valid,SPromote.WordView.valid,physical])
    simpa only [SClean.Interpretation.view,SPromote.WordView.view,physical,↓reduceDIte,
      show register.toNat ≠ 33 by omega,↓reduceIte] using value
  · simp only [physical,↓reduceIte,↓reduceDIte]
    cases stack with
    | false => rfl
    | true =>
      have value := holds 33 (Or.inr rfl) (by decide)
      exact value

theorem meaning_address (base : Reg) (mode : Address) (live : List Nat)
    (values : Nat → Term) (term : Term) (environment : Variable → Addr)
    (frame : Addr) (state : Arm64.State) (holds : Meaning live values environment frame state)
    (needed : ∀ q ∈ SPromote.Static.register base ++ SPromote.Static.addressInputs mode, q ∈ live)
    (checked : Symbolic.address base mode values = some term) :
    term.eval environment = (Arm64.address state base mode).1 := by
  have first := meaning_read live values environment frame state holds base true
    (fun q member => needed q (List.mem_append_left _ member))
  cases mode with
  | offset off =>
    by_cases isZero : off = 0
    · subst off
      simp only [Symbolic.address,↓reduceIte,Option.some.injEq] at checked
      subst term
      simp [Arm64.address,first]
    · simp only [Symbolic.address,isZero,↓reduceIte,Option.some.injEq] at checked
      subst term
      simp [Symbolic.norm,Term.normalize_eval,apply_eval,Operation.eval,Arm64.Width.bits,Term.eval,first,
        Arm64.address,Lower.add_value]
  | reg register extension amount =>
    have second := meaning_read live values environment frame state holds register false
      (fun q member => needed q (List.mem_append_right _ member))
    cases extension <;> simp only [Symbolic.address] at checked
    all_goals first | contradiction | skip
    cases checked
    simp [Symbolic.norm,Term.normalize_eval,apply_eval,Operation.eval,Arm64.Width.bits,Arm64.shift,
      first,second,Arm64.address,Arm64.extend,Lower.add_value]
  | pre off | post off => contradiction

theorem meaning_scalar (row : SClean.Demand.Row) (instruction : Instr) (values next : Nat → Term)
    (environment : Variable → Addr) (frame : Addr) (state : Arm64.State)
    (holds : Meaning row.live values environment frame state)
    (valid : SClean.DemandSound.CheckedEffects row instruction)
    (form : SClean.PureForms.check instruction = true)
    (checked : Symbolic.scalar instruction values = some next) :
    Meaning row.out next environment frame (Arm64.exec instruction state) := by
  have compiled : SClean.Symbolic.executeScalar instruction values = some next := by
    unfold Symbolic.scalar at checked
    cases found : SClean.Scalar.compile instruction values with
    | none => simp only [found,Bind.bind,Option.bind] at checked; contradiction
    | some action => simpa only [SClean.Symbolic.executeScalar,found,Bind.bind,Option.bind,Pure.pure] using checked
  have supported : SPromote.PureSound.supported instruction = true := by
    unfold SClean.Symbolic.executeScalar at compiled
    cases instruction <;> simp only [SClean.Scalar.compile] at compiled <;> first | contradiction | rfl
  have effectExists : ∃ summary, SPromote.Static.effects instruction = some summary := by
    cases instruction <;> simp only [SPromote.PureSound.supported] at supported <;> first | contradiction | exact ⟨_,rfl⟩
  obtain ⟨summary,effect⟩ := effectExists
  exact SClean.StackRows.pure row instruction values next environment frame state summary ⟨row.uses,row.definitions⟩
    compiled effect form valid.effect valid.uses valid.carry holds

theorem meaning_snapshot (live : List Nat) (values : Replay.Pair) (environment : Variable → Addr)
    (frame : Addr) (source target : Arm64.State)
    (sourceHolds : Meaning live values.source environment frame source)
    (bounded : ∀ q ∈ live, q < 34) :
    Meaning live (Replay.interpret (Replay.reify values)).source environment frame source := by
  intro q member allowed
  have bound : q < 34 := member.elim (bounded q) (fun equal => by omega)
  rw [show (Replay.interpret (Replay.reify values)).source q = values.source q from
    SClean.Tables.get_snapshot (List.range 34) values.source q (List.mem_range.mpr bound)]
  exact sourceHolds q member allowed

theorem memory_load (state : Arm64.State) (size : Size) (destination base : Reg) (mode : Address)
    (scalar : size ≠ .q) (noWriteback : (Arm64.address state base mode).2 = none) :
    Arm64.exec (.memory true size destination base mode) state =
      {state.writeX destination ((state.mem.readLE (Arm64.address state base mode).1 size.bytes).setWidth 64)
       with pc := state.pc+4} := by
  change {Arm64.execMemory state true size destination base mode with pc := state.pc+4} = _
  simp only [Arm64.execMemory,↓reduceIte,show (size == Size.q) = false from by cases size <;> first | rfl | contradiction,
    Bool.false_eq_true,↓reduceIte,Arm64.writeback,noWriteback]

theorem memory_store (state : Arm64.State) (size : Size) (input base : Reg) (mode : Address)
    (scalar : size ≠ .q) (noWriteback : (Arm64.address state base mode).2 = none) :
    Arm64.exec (.memory false size input base mode) state =
      {state with
        mem := state.mem.writeLE (Arm64.address state base mode).1 size.bytes
          ((state.readX input).setWidth (8*size.bytes))
        pc := state.pc+4} := by
  change {Arm64.execMemory state false size input base mode with pc := state.pc+4} = _
  have small : 8*size.bytes ≤ 128 := by cases size <;> simp_all [Size.bytes]
  simp only [Arm64.execMemory,Bool.false_eq_true,↓reduceIte,
    show (size == Size.q) = false from by cases size <;> first | rfl | contradiction,Arm64.writeback,noWriteback]
  rw [BitVec.setWidth_setWidth_of_le _ small]

theorem load_view (frame : Addr) (state : Arm64.State) (size : Size) (destination base : Reg) (mode : Address)
    (scalar : size ≠ .q) (physical : destination.toNat < 31)
    (noWriteback : (Arm64.address state base mode).2 = none) (q : Nat) :
    SClean.Interpretation.view frame (Arm64.exec (.memory true size destination base mode) state) q =
      if q = destination.toNat then (state.mem.readLE (Arm64.address state base mode).1 size.bytes).setWidth 64
      else SClean.Interpretation.view frame state q := by
  rw [memory_load state size destination base mode scalar noWriteback]
  unfold SClean.Interpretation.view SPromote.WordView.view
  by_cases stack : q = 33
  · subst q
    simp [Arm64.State.writeX,physical,show (33 : Nat) ≠ destination.toNat by omega]
  · simp only [stack,↓reduceIte,Arm64.State.writeX,physical,↓reduceDIte]
    by_cases hit : q = destination.toNat
    · subst q
      simp [physical]
    · by_cases register : q < 31
      · simp [register,hit,show (⟨q,register⟩ : Fin 31) ≠ ⟨destination.toNat,physical⟩ from by intro equal; exact hit (congrArg Fin.val equal)]
      · simp [register,hit]

end STune.Split.Safety
