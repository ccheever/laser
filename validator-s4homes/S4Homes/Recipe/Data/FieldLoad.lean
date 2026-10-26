import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.Address
import S4Homes.Recipe.Data.Memory

/-!
[observed] Syntax port of `S4Homes/R3/Data/FieldLoad.lean` to the atomic recipe builder.

[inferred] Scalar loads use the successful source access for byte permissions
and initialization. Boolean fields normalize every nonzero public byte.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — execute the checked field load rather than assuming its value.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc Validator.Lower.FragmentV1.Recipe Simulation.Frames
open Simulation.Statements (bind_ok)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem scalar_sizeOf (ty : Ty) (scalar : ty ≠ .lane128) :
    FragmentV1Alloc.sizeOf ty = .ok (scalarSize ty) := by
  cases ty with
  | bool => rfl
  | int width sign kind => cases width <;> rfl
  | lane128 => exact False.elim (scalar rfl)

def loadField (ty : Ty) : Build Unit := do
  memoryAt true (← sizeOf ty) 0 0 0
  if ty == .bool then compare 0 31; setCondition 0 1

theorem loadField_scalar {ty : Ty} {input output : BuildState}
    (run : (loadField ty).run input = .ok ((), output)) : ty ≠ .lane128 := by
  intro same
  subst ty
  cases run

theorem loadField_recipe (ty : Ty) (scalar : ty ≠ .lane128) :
    ActionCode (loadField ty) (Validator.Lower.FragmentV1.Recipe.fieldLoad ty) := by
  unfold loadField Validator.Lower.FragmentV1.Recipe.fieldLoad
  have size : (liftM (sizeOf ty) : Build Arm64.Size) = pure (scalarSize ty) := by
    rw [scalar_sizeOf ty scalar]; rfl
  rw [size]
  simp only [pure_bind]
  apply R3.action_sequence _ _ _ _ (action_memoryAt true (scalarSize ty) 0 0 0)
  by_cases bool : ty = .bool
  · subst ty
    exact action_sequence _ _ _ _ (action_instruction _) (action_instruction _)
  · have boolEq : (ty == .bool) = false := by cases ty <;> first | rfl | exact False.elim (bool rfl)
    simp only [boolEq, Bool.false_eq_true, ite_false, bool]
    exact action_pure

theorem select_other (s : Arm64.State) (r : Fin 31) (nonzero : r ≠ 0) :
    (Arm64.exec (.select .x64 .csinc (reg 0) 31 31 0) s).x r = s.x r := by
  rw [exec_csinc]
  change (s.writeX (reg 0) _).x r = s.x r
  exact write_reg_other s 0 r _ nonzero

theorem Scratch.booleanizeB : Scratch (booleanizeB 0 0) where
  linear := rfl
  memory s := by rw [booleanizeB_equiv]; exact booleanize_mem s 0 0
  other s r h0 _ _ _ _ := by
    rw [booleanizeB_equiv]
    change (Arm64.exec (.select .x64 .csinc (reg 0) 31 31 0) (Arm64.exec (compareZero 0) s)).x r = s.x r
    rw [select_other _ _ h0, compareZero_correct]
  noStores i hi s := by
    change i ∈ [compareZeroB 0, .select .x64 .csinc (reg 0) 31 31 0] at hi
    simp only [List.mem_cons, List.not_mem_nil, or_false] at hi
    rcases hi with rfl | rfl <;> rfl

theorem Scratch.fieldLoad (ty : Ty) (scalar : ty ≠ .lane128) : Scratch (Validator.Lower.FragmentV1.Recipe.fieldLoad ty) := by
  unfold Validator.Lower.FragmentV1.Recipe.fieldLoad
  apply (Scratch.load (scalarSize ty) 0 0 0 (scalarSize_ne_q ty scalar) (Or.inl rfl)).append
  split
  · exact Scratch.booleanizeB
  · exact Scratch.nil

theorem fieldLoad_safe {p : Program} {image : Image} {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (data : DataRel p image a ir s) (ty : Ty) (scalar : ty ≠ .lane128) (addr : Addr)
    (region : Name) (role : BufferRole) (site : Site)
    (allowed : Showcase.FragmentV1.AccessAllowed p a ir.state ⟨region, role, false, addr, ty.bytes, site⟩)
    (nonprivate : role ≠ .frames) (address : s.machine.x 0 = addr) : Word.Safe (Validator.Lower.FragmentV1.Recipe.fieldLoad ty) s := by
  have access := source_access_machine data allowed nonprivate
  unfold Validator.Lower.FragmentV1.Recipe.fieldLoad
  apply (Word.safe_append _ _ s).mpr
  refine ⟨?_, ?_⟩
  · unfold compactMemoryAt
    rw [directOffset_zero]
    refine ⟨?_, trivial⟩
    intro event member
    have same : event = ⟨true, addr, ty.bytes⟩ := by
      simpa only [Lower.accesses, Arm64.address, read_reg, address, BitVec.add_zero,
        (scalar_size_bytes ty scalar).1, List.mem_singleton] using member
    exact same ▸ access
  · split
    · exact Word.safe_of_no_access _ _ (by
        intro i hi state
        simp only [booleanizeB, List.mem_cons, List.not_mem_nil, or_false] at hi
        rcases hi with rfl | rfl <;> rfl)
    · trivial

theorem fieldLoad_segment {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static atomicWide p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (data : DataRel p image a ir s) (ty : Ty) (scalar : ty ≠ .lane128) (addr : Addr)
    (region : Name) (role : BufferRole) (site : Site)
    (allowed : Showcase.FragmentV1.AccessAllowed p a ir.state ⟨region, role, false, addr, ty.bytes, site⟩)
    (nonprivate : role ≠ .frames) (address : s.machine.x 0 = addr) (start : Nat)
    (slice : CodeSlice image (Validator.Lower.FragmentV1.Recipe.fieldLoad ty) start)
    (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start) :
    ∃ t, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.x 0 = valueBits (ty.read ir.state.mem addr) ∧
      t.machine.pc = a.imageBase+BitVec.ofNat 64 (start+4*(Validator.Lower.FragmentV1.Recipe.fieldLoad ty).length) := by
  have scratch := Scratch.fieldLoad ty scalar
  have snapshot : s.entry.input = a := by obtain ⟨_, related⟩ := data; exact related.snapshot.1
  obtain ⟨segment, related⟩ := scratch.execute static data (slice.located scratch.linear snapshot pc)
    (fieldLoad_safe data ty scalar addr region role site allowed nonprivate address)
  refine ⟨_, segment, related, ?_, ?_⟩
  · rw [Word.execute_machine]
    exact fieldLoad_source_value data ty addr region role site allowed nonprivate scalar address
  · rw [Word.execute_machine, linear_pc _ _ scratch.linear, pc, BitVec.ofNat_add, BitVec.add_assoc]

#print axioms fieldLoad_segment
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
