import SPromote.EntryScope

/-!
[inferred] Constants, moves and bounded private-home recipes have no ordinary
public access. These are syntactic checks on the existing emitted recipes.
-- @ref LLP 0002.003#118-s4-the-route — share public-scope facts across expression and data rows.
-/
namespace SPromote.FreeRecipes
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Recipe
set_option maxRecDepth 1000000
set_option maxHeartbeats 300000
set_option backward.isDefEq.respectTransparency false

theorem no_access (frame codeBase : Addr) (instructions : List Arm64.Instr) (source : FragmentV1Machine.State)
    (pure : ∀ instruction ∈ instructions, ∀ state, Lower.accesses instruction state = []) :
    PublicScope.Path frame codeBase instructions source := by
  induction instructions generalizing source with
  | nil => trivial
  | cons instruction rest ih =>
    refine ⟨?_,ih (Word.exec instruction source) (fun next member state => pure next (List.mem_cons_of_mem _ member) state)⟩
    cases instruction with
    | memory load size rt base address =>
      change if base.toNat = 6 ∨ base.toNat = 16 then True else
        ∀ event ∈ Lower.accesses (.memory load size rt base address) source.machine,
          ∀ byte, byte < event.bytes → Boundary.DataByte frame codeBase (event.addr+BitVec.ofNat 64 byte)
      split
      · trivial
      · intro event member
        rw [pure _ List.mem_cons_self source.machine] at member
        contradiction
    | _ => trivial

theorem constant (dst : Fin 31) (value : Addr) : (compactConstant dst value).all EntryScope.free = true := by
  simp only [compactConstant,List.all_append,List.all_cons,List.all_nil,EntryScope.free,Bool.true_and,widePart]
  split <;> split <;> split <;> rfl

theorem move (dst src : Fin 31) : ([Recipe.move dst src]).all EntryScope.free = true := rfl

theorem memory (load : Bool) (size : Arm64.Size) (rt base : Fin 31) (offset : Nat)
    (direct : directOffset size offset = true) (privateBase : base = 6 ∨ base = 16) :
    (compactMemoryAt load size rt base offset).all EntryScope.free = true := by
  rw [compactMemoryAt,direct]
  rcases privateBase with rfl | rfl <;> rfl

theorem frame (load : Bool) (rt : Fin 31) (offset : Nat) (aligned : offset%8 = 0) (bound : offset < 32768) :
    (compactMemoryAt load .x rt 6 offset).all EntryScope.free = true := by
  apply memory load .x rt 6 offset _ (Or.inl rfl)
  simp only [directOffset,Arm64.Size.bytes,decide_eq_true_eq]
  omega

theorem borrowed (load : Bool) (rt : Fin 31) :
    (compactMemoryAt load .x rt 16 0).all EntryScope.free = true := by
  exact memory load .x rt 16 0 (by decide) (Or.inr rfl)

theorem read_home (layout : FunctionFrame) (home : Home)
    (aligned : (layout.offset+home.offset)%8 = 0) (bound : layout.offset+home.offset < 32768) :
    (S4Homes.R3.readHomeCode layout home).all EntryScope.free = true := by
  unfold S4Homes.R3.readHomeCode
  split
  · simp only [List.all_append,frame true 16 _ aligned bound,borrowed true 0,Bool.true_and]
  · cases register : home.register with
    | some r => rfl
    | none => exact frame true 0 _ aligned bound

theorem write_home (layout : FunctionFrame) (home : Home)
    (aligned : (layout.offset+home.offset)%8 = 0) (bound : layout.offset+home.offset < 32768) :
    (S4Homes.R3.writeHomeCode layout home).all EntryScope.free = true := by
  unfold S4Homes.R3.writeHomeCode
  split
  · simp only [List.all_append,frame true 16 _ aligned bound,borrowed false 0,Bool.true_and]
  · cases register : home.register with
    | some r => rfl
    | none => exact frame false 0 _ aligned bound

theorem home_operand (layout : FunctionFrame) (home : Home)
    (aligned : (layout.offset+home.offset)%8 = 0) (bound : layout.offset+home.offset < 32768) :
    (S4Homes.Recipe.homeOperandCode layout home).all EntryScope.free = true := by
  unfold S4Homes.Recipe.homeOperandCode
  split
  · simp only [List.all_append,frame true 16 _ aligned bound,borrowed true 1,Bool.true_and]
  · cases register : home.register with
    | some r => rfl
    | none => exact frame true 1 _ aligned bound

theorem write_home_length (layout : FunctionFrame) (home : Home)
    (aligned : (layout.offset+home.offset)%8 = 0) (bound : layout.offset+home.offset < 32768) :
    (S4Homes.R3.writeHomeCode layout home).length ≤ 2 := by
  have direct : directOffset .x (layout.offset+home.offset) = true := by
    simp only [directOffset,Arm64.Size.bytes,decide_eq_true_eq]
    omega
  unfold S4Homes.R3.writeHomeCode
  split
  · simp only [List.length_append,compactMemoryAt,direct,show directOffset .x 0 = true from rfl,ite_true,List.length_cons,List.length_nil]
    omega
  · cases register : home.register with
    | some r => change 1 ≤ 2; omega
    | none => simp only [compactMemoryAt,direct,ite_true,List.length_cons,List.length_nil]; omega

theorem allocated_slot (p : Program) (candidate : AllocationCandidate)
    (allocation : AllocationValid p candidate) (small : p.entry.frameBytes ≤ 32768)
    (layout : FunctionFrame) (member : layout ∈ candidate.frames) (offset : Nat) (slot : offset ∈ layout.slots) :
    (layout.offset+offset)%8 = 0 ∧ layout.offset+offset < 32768 := by
  have layoutFacts := allocation.2.2.1 layout member
  have layoutAlign := layoutFacts.2.1
  have slotFacts := layoutFacts.2.2.2.2.2.1 offset slot
  have bound := allocation_slot_bound p candidate allocation layout member offset slot
  constructor <;> omega

theorem allocated_temporary (p : Program) (candidate : AllocationCandidate)
    (allocation : AllocationValid p candidate) (small : p.entry.frameBytes ≤ 32768)
    (layout : FunctionFrame) (member : layout ∈ candidate.frames) (depth : Nat) (bound : depth < layout.temporaries.length) :
    (layout.offset+layout.temporaries[depth]!)%8 = 0 ∧ layout.offset+layout.temporaries[depth]! < 32768 := by
  apply allocated_slot p candidate allocation small layout member
  have temporary := S4Homes.R3.ExpressionProof.temporary_member layout depth bound
  simp only [FunctionFrame.slots,List.mem_append,temporary,or_true,true_or]

#print axioms constant
#print axioms read_home
#print axioms write_home
end SPromote.FreeRecipes
