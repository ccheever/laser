import SClean.Split.Values.Source.PublicScope
import SPromote.PointerClass

/-!
[inferred] The reached-read classification separates ordinary bytes, one
borrowed private word, and the unique pool site. Pool bounds and actual byte
equality remain obligations of the cleanup interpretation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve the read's origin instead of assuming its value.
-/
namespace SClean.Split.Values.Source
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SPromote
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def ReadClass (frame code : Addr) (poolOffset : Nat) (pc : Addr) (event : Lower.Access) : Prop :=
  (∀ byte, byte < event.bytes → Byte frame code (event.addr+BitVec.ofNat 64 byte)) ∨
    (event.bytes = 8 ∧ ∃ offset ∈ SPromote.Context.proposal.taken, event.addr = frame+BitVec.ofNat 64 offset) ∨
    pc = code+BitVec.ofNat 64 poolOffset

def ReadPrimitive (frame code : Addr) (poolOffset : Nat) (instruction : Arm64.Instr)
    (source : FragmentV1Machine.State) : Prop :=
  match instruction with
  | .memory true _ _ base _ =>
    if base.toNat = 6 then True else
      ∀ event ∈ Lower.accesses instruction source.machine, ReadClass frame code poolOffset source.machine.pc event
  | _ => True

def ReadPath (frame code : Addr) (poolOffset : Nat) : List Arm64.Instr → FragmentV1Machine.State → Prop
  | [],_ => True
  | instruction::rest,source => ReadPrimitive frame code poolOffset instruction source ∧
      ReadPath frame code poolOffset rest (Word.exec instruction source)

theorem read_path_append (frame code : Addr) (poolOffset : Nat) (left right : List Arm64.Instr)
    (source : FragmentV1Machine.State) :
    ReadPath frame code poolOffset (left++right) source ↔
      ReadPath frame code poolOffset left source ∧ ReadPath frame code poolOffset right (Word.execute left source) := by
  induction left generalizing source with
  | nil => simp [ReadPath,Word.execute]
  | cons instruction rest ih => simp [ReadPath,Word.execute,ih,and_assoc]

theorem source_read_class (frame code : Addr) (facts : SPromote.Pointers.Facts)
    (source : FragmentV1Machine.State) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (nonframe : rn.val ≠ 6) (pointers : SPromote.Pointers.Holds frame facts source.machine)
    (borrowed : SPromote.Pointers.borrowedCheck facts (.memory true size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) = true)
    (publicBytes : PublicScope.Primitive frame code (.memory true size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) source) :
    ReadClass frame code 20056 source.machine.pc ⟨true,source.machine.x rn+offset,size.bytes⟩ := by
  by_cases pointer : rn.val = 16
  · have same : rn = (16 : Fin 31) := Fin.ext pointer
    subst rn
    change (decide (size = .x) && decide (offset = 0) &&
      (SPromote.Abstract.lookup 16 facts.known).any SPromote.Context.proposal.taken.contains) = true at borrowed
    simp only [Bool.and_eq_true,decide_eq_true_eq] at borrowed
    rcases borrowed with ⟨⟨rfl,rfl⟩,known⟩
    cases found : SPromote.Abstract.lookup 16 facts.known with
    | none => simp only [found,Option.any_none,Bool.false_eq_true] at known
    | some origin =>
      have member : origin ∈ SPromote.Context.proposal.taken := by
        simpa only [found,Option.any_some,List.contains_iff_mem] using known
      have address : source.machine.x 16 = frame+BitVec.ofNat 64 origin := pointers 16 origin found
      exact Or.inr (Or.inl ⟨rfl,origin,member,(BitVec.add_zero _).trans address⟩)
  · change (if (Recipe.reg rn).toNat = 6 ∨ (Recipe.reg rn).toNat = 16 then True else _) at publicBytes
    simp only [Recipe.reg_toNat,nonframe,pointer,or_self,↓reduceIte] at publicBytes
    by_cases pool : source.machine.pc = code+20056
    · exact Or.inr (Or.inr pool)
    · apply Or.inl
      intro byte bound
      have member : (⟨true,source.machine.x rn+offset,size.bytes⟩ : Lower.Access) ∈
          Lower.accesses (.memory true size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) source.machine := by
        simp only [Lower.accesses,Arm64.address,Recipe.read_reg,List.mem_singleton]
      exact (publicBytes _ member byte bound).resolve_right pool

set_option maxHeartbeats 0 in
theorem promoted_pool_point : SPromote.Target.point 4996 = 4996 := by decide +kernel

theorem pool_index (code pc : Addr) (index : Nat) (bound : index < 8967)
    (position : pc = (code+72)+BitVec.ofNat 64 (4*index))
    (pool : pc = code+20056) : index = 4996 := by
  have bytes : BitVec.ofNat 64 (72+4*index) = (20056 : Addr) := by
    rw [BitVec.ofNat_add]
    bv_omega
  have numeric := congrArg BitVec.toNat bytes
  rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)] at numeric
  change 72+4*index = 20056 at numeric
  omega

theorem relocate_class (frame code : Addr) (index : Nat) (bound : index < 8967)
    (sourcePC targetPC : Addr)
    (sourcePosition : sourcePC = (code+72)+BitVec.ofNat 64 (4*index))
    (targetPosition : targetPC = code+BitVec.ofNat 64 (4*SPromote.Target.point index))
    (event : Lower.Access) (classified : ReadClass frame code 20056 sourcePC event) :
    ReadClass frame code 19984 targetPC event := by
  rcases classified with ordinary | borrowed | pool
  · exact Or.inl ordinary
  · exact Or.inr (Or.inl borrowed)
  · have same := pool_index code sourcePC index bound sourcePosition pool
    subst index
    apply Or.inr ∘ Or.inr
    rw [targetPosition,promoted_pool_point]

#print axioms source_read_class
#print axioms relocate_class
end SClean.Split.Values.Source
