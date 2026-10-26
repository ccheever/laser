import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.AddressSyntax
import S4Homes.R3.ReadOnly

/-!
[observed] Syntax port of `S4Homes/R3/Data/Scratch.lean` to the atomic recipe builder.

[inferred] Address and field-load recipes preserve memory and use scratch
registers only. Access safety is proved separately for each actual load.
-- @ref LLP 0002.003#34-producers — preserve all data relation fields across scalar address and load recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 Validator.Lower.FragmentV1.Recipe Simulation.Frames
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

structure Scratch (code : List Arm64.Instr) : Prop where
  linear : Validator.Lower.FragmentV1.Recipe.linear code = true
  memory : ∀ s, (Lower.execList code s).mem = s.mem
  other : ∀ s (r : Fin 31), r ≠ 0 → r ≠ 1 → r ≠ 2 → r ≠ 16 → r ≠ 17 →
    (Lower.execList code s).x r = s.x r
  noStores : ∀ i ∈ code, ∀ s, Arm64.Conformance.stores i s = []

theorem Scratch.append {left right : List Arm64.Instr} (first : Scratch left) (second : Scratch right) :
    Scratch (left++right) where
  linear := by rw [linear_append, first.linear, second.linear]; rfl
  memory s := by rw [Lower.execList_append, second.memory, first.memory]
  other s r h0 h1 h2 h16 h17 := by
    rw [Lower.execList_append, second.other _ r h0 h1 h2 h16 h17, first.other _ r h0 h1 h2 h16 h17]
  noStores i hi s := by
    rcases List.mem_append.mp hi with hi | hi
    · exact first.noStores i hi s
    · exact second.noStores i hi s

theorem Scratch.nil : Scratch [] := ⟨rfl, fun _ => rfl, fun _ _ _ _ _ _ _ => rfl, by simp⟩

theorem Scratch.constant (dst : Fin 31) (scratch : dst = 0 ∨ dst = 1 ∨ dst = 2 ∨ dst = 16 ∨ dst = 17)
    (value : Addr) : Scratch (compactConstant dst value) where
  linear := compactConstant_linear _ _
  memory := fun s => compactConstant_mem s dst value
  other s r h0 h1 h2 h16 h17 := compactConstant_other s dst r value (by rcases scratch with rfl | rfl | rfl | rfl | rfl <;> assumption)
  noStores := constant_no_stores dst value

theorem Scratch.add (lhs rhs : Fin 31) : Scratch [Validator.Lower.FragmentV1.Recipe.add 0 lhs rhs] where
  linear := rfl
  memory s := by simp [Validator.Lower.FragmentV1.Recipe.add_correct]
  other s r h0 _ _ _ _ := by simp [Validator.Lower.FragmentV1.Recipe.add_correct, write_reg_other, h0]
  noStores i hi s := by have same := List.mem_singleton.mp hi; subst i; rfl

theorem Scratch.multiply : Scratch [mul 0 0 1] where
  linear := rfl
  memory s := by simp [mul_correct]
  other s r h0 _ _ _ _ := by simp [mul_correct, write_reg_other, h0]
  noStores i hi s := by have same := List.mem_singleton.mp hi; subst i; rfl

theorem Scratch.load (size : Arm64.Size) (rt base : Fin 31) (offset : Nat)
    (scalar : size ≠ .q) (target : rt = 0 ∨ rt = 1 ∨ rt = 16) :
    Scratch (compactMemoryAt true size rt base offset) where
  linear := compactMemoryAt_linear _ _ _ _ _
  memory s := compactMemoryAt_load_mem s size rt base offset scalar
  other s r h0 h1 _ h16 h17 := compactMemoryAt_load_other s size rt base r offset scalar
    (by rcases target with rfl | rfl | rfl <;> assumption) h17
  noStores := Simulation.Expressions.compactLoad_noStores size rt base offset

theorem adr_correct (s : Arm64.State) (dst : Fin 31) (offset : Addr) :
    Arm64.exec (.adr false (reg dst) offset) s = {s.writeX (reg dst) (s.pc+offset) with pc := s.pc+4} := rfl

theorem Scratch.adr (offset : Addr) : Scratch [.adr false 1 offset] where
  linear := rfl
  memory s := by
    change (Arm64.exec (.adr false (reg 1) offset) s).mem = _
    rw [adr_correct, write_reg_mem]
  other s r _ h1 _ _ _ := by
    change (Arm64.exec (.adr false (reg 1) offset) s).x r = _
    rw [adr_correct, write_reg_other _ _ _ _ h1]
  noStores i hi s := by have same := List.mem_singleton.mp hi; subst i; rfl

theorem Scratch.offset (offset : Nat) : Scratch (fieldOffsetCode offset) := by
  unfold fieldOffsetCode
  split
  · exact (Scratch.constant 2 (Or.inr (Or.inr (Or.inl rfl))) _).append (Scratch.add 0 2)
  · exact Scratch.nil

theorem Scratch.addressPrefix (layout : Layout) : Scratch (addressPrefix layout) :=
  (Scratch.constant 1 (Or.inr (Or.inl rfl)) _).append Scratch.multiply

theorem Scratch.addressSuffix (field : Field) : Scratch (addressSuffix field) :=
  (Scratch.add 1 0).append (Scratch.offset field.offset)

theorem Scratch.execute {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static atomicWide p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    {code : List Arm64.Instr} (scratch : Scratch code) (data : DataRel p image a ir s)
    (located : Word.Located image code s) (safe : Word.Safe code s) :
    Word.Segment image s (Word.execute code s) ∧ DataRel p image a ir (Word.execute code s) := by
  obtain ⟨pc, related⟩ := data
  have preserved := Word.reserved_execute code s (fun i hi => static.placement.2.2.2.2.2.2.2.2.2.2.1 i
    (Word.located_member image code s located i hi))
  refine ⟨⟨code, rfl, located, safe⟩, ?_⟩
  apply R3.dataRel_readOnly p image a ir (withPC s pc) (Word.execute code s) related
    (by rw [Word.execute_machine]; exact scratch.memory s.machine)
    (execute_no_stores code s scratch.noStores) (Word.execute_entry code s) ?_
    preserved.2.1 preserved.1 preserved.2.2
  intro layout hl home hm r hr
  have bounds := (allocated_register_bounds p image.allocation static.allocation layout hl home hm r hr).1
  rw [Word.execute_machine]
  apply scratch.other
  all_goals (intro same; have equal := congrArg Fin.val same; omega)

#print axioms Scratch.execute
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
