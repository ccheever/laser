import Validator.Lower.Placement
import Validator.Lower.ProgramCounter

/-!
[inferred] Certificates describe execution paths through the fixed words; the
fetch theorem reconstructs every decode from placement and per-step byte frames.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — stores preserve future fetches.
-/
namespace Validator.Lower
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def At (base : Addr) (i : Arm64.Instr) (s : Arm64.State) : Prop :=
  ∃ j : Fin IdentImage.words.length, s.pc = base + BitVec.ofNat 64 (4*j.val) ∧
    IdentImage.intended[j.val]'(by have := j.isLt; simpa [IdentImage.words, IdentImage.intended] using this) = i

def FramedPath (base : Addr) (out : Region) : List Arm64.Instr → Arm64.State → Prop
  | [], _ => True
  | i::is, s => At base i s ∧ OutsideEq out s.mem (Arm64.exec i s).mem ∧
      FramedPath base out is (Arm64.exec i s)

theorem framed_fetches (a : Showcase.Spec.Args) (base : Addr)
    (hn : (imageRegion base).NoWrap) (hd : (imageRegion base).Disjoint (outputRegion a))
    (is : List Arm64.Instr) (s : Arm64.State) (hp : Placed s.mem base)
    (h : FramedPath base (outputRegion a) is s) : Fetches is s := by
  induction is generalizing s with
  | nil => trivial
  | cons i is ih =>
    rcases h with ⟨⟨j,hpc,hi⟩,hf,ht⟩
    refine ⟨?_, ih _ (placed_frame s.mem _ a base hp hn hd hf) ht⟩
    rw [hpc, placed_decode _ _ hp j.val j.isLt, hi]

theorem framed_placed (a : Showcase.Spec.Args) (base : Addr)
    (hn : (imageRegion base).NoWrap) (hd : (imageRegion base).Disjoint (outputRegion a))
    (is : List Arm64.Instr) (s : Arm64.State) (hp : Placed s.mem base)
    (h : FramedPath base (outputRegion a) is s) : Placed (execList is s).mem base := by
  induction is generalizing s with
  | nil => exact hp
  | cons i is ih => exact ih _ (placed_frame _ _ a base hp hn hd h.2.1) h.2.2

@[simp] theorem outside_refl (r : Region) (m : Mem) : OutsideEq r m m := by intros _ _; rfl
@[simp] theorem framed_nil (base : Addr) (r : Region) (s : Arm64.State) : FramedPath base r [] s := trivial
@[simp] theorem framed_cons (base : Addr) (r : Region) (i : Arm64.Instr) (is : List Arm64.Instr) (s : Arm64.State) :
    FramedPath base r (i::is) s ↔ At base i s ∧ OutsideEq r s.mem (Arm64.exec i s).mem ∧
      FramedPath base r is (Arm64.exec i s) := Iff.rfl
@[simp] theorem framed_append (base : Addr) (r : Region) (xs ys : List Arm64.Instr) (s : Arm64.State) :
    FramedPath base r (xs++ys) s ↔ FramedPath base r xs s ∧ FramedPath base r ys (execList xs s) := by
  induction xs generalizing s with
  | nil => simp [FramedPath]
  | cons x xs ih => simp [FramedPath, ih, and_assoc]

/-- [inferred] A finite, decoded image supplies this static program-point fact. -/
theorem at_index (base : Addr) (j : Fin IdentImage.words.length) (s : Arm64.State)
    (hpc : s.pc = base + BitVec.ofNat 64 (4*j.val)) :
    At base (IdentImage.intended[j.val]'(by have := j.isLt; simpa [IdentImage.words, IdentImage.intended] using this)) s :=
  ⟨j,hpc,rfl⟩

#print axioms framed_fetches
#print axioms framed_placed
#print axioms framed_append
#print axioms at_index
end Validator.Lower
