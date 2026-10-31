import SDscan.Split.InlineIdent.Helper.Code
import SDscan.Split.InlineIdent.Helper.Effects

/-! [inferred] Local physical paths are checked against actual target words.
No blanket decoding assertion is made for the image's unvisited zero holes.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — connect local simulations to actual fetching.
-/
namespace SDscan.Split.InlineIdent.Helper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def atTarget (index : Nat) : Arm64.Instr := (targetCode[index-1832]?).getD (.branch false 0)

theorem after_inline : after 1 = imageAt 2 := rfl
theorem inline_word_count : (after 1).words.length = 6105 := word_count 2

def interval : Nat → Nat → List Nat
  | _,0 => []
  | start,count+1 => start::interval (start+1) count

abbrev Follows := SShape.Split.Control.machineFollows

theorem follows_append (get : Nat → Arm64.Instr) (base : Addr)
    (left right : List Nat) (s : Arm64.State) :
    Follows get base (left++right) s ↔
      Follows get base left s ∧ Follows get base right (Lower.execList (left.map get) s) := by
  induction left generalizing s with
  | nil => simp [SShape.Split.Control.machineFollows,Lower.execList]
  | cons index rest ih =>
    simp [SShape.Split.Control.machineFollows,Lower.execList,ih,and_assoc]

theorem linear_follows (get : Nat → Arm64.Instr) (base : Addr) (start count : Nat)
    (s : Arm64.State) (pc : s.pc = base+BitVec.ofNat 64 (4*start))
    (straight : ∀ index ∈ interval start count, Lower.Utf8Layer.Straight (get index) = true) :
    Follows get base (interval start count) s := by
  induction count generalizing start s with
  | zero => trivial
  | succ count ih =>
    refine ⟨pc,ih (start+1) (Arm64.exec (get start) s) ?_ ?_⟩
    · rw [Lower.Utf8Layer.straight_pc _ (straight start (List.mem_cons_self ..)),pc]
      simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
    · intro index member
      exact straight index (List.mem_cons_of_mem start member)

theorem target_decode (index : Nat) (lower : 1832 ≤ index) (upper : index < 1875) :
    Arm64.decode ((after 1).words[index]!) = some (atTarget index) := by
  rw [after_inline]
  have bound : index-1832 < targetCode.size := by change index-1832 < 43; omega
  have row := List.all_eq_true.mp target_checked (index-1832) (List.mem_range.mpr bound)
  have position : 1832+(index-1832) = index := by omega
  simpa only [pinned,position,decide_eq_true_eq,atTarget,
    Array.getElem?_eq_getElem bound,Option.getD_some] using row

theorem target_codePC (base : Addr) (aligned : base.toNat%4 = 0)
    (nowrap : base.toNat+24420 ≤ 2^64) (index : Nat) (bound : index < 4359) :
    CodePC (after 1).words (after 1).codeBitmap base (base+BitVec.ofNat 64 (4*index)) := by
  have value := Lower.add_toNat base (4*index) (by omega)
  have count : (after 1).words.length = 6105 := word_count 2
  refine ⟨?_,?_,?_⟩
  · rw [value,Nat.add_mod,aligned]
    simp
  · change base.toNat ≤ (base+BitVec.ofNat 64 (4*index)).toNat ∧
      (base+BitVec.ofNat 64 (4*index)).toNat < base.toNat+4*(after 1).words.length
    rw [value,count]
    omega
  · rw [value]
    have offset : (base.toNat+4*index-base.toNat)/4 = index := by omega
    rw [offset]
    change (List.replicate 4359 true ++ List.replicate (6105-4359) false)[index]? = some true
    rw [List.getElem?_append_left (by simpa using bound)]
    rw [List.getElem?_replicate]
    simp only [bound,ite_true]

theorem fetched_of_follows (indices : List Nat) (s : FragmentV1Machine.State)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 1) s)
    (follows : Follows atTarget s.entry.input.imageBase indices s.machine)
    (bounds : ∀ index ∈ indices, 1832 ≤ index ∧ index < 1875)
    (safe : Word.Safe (indices.map atTarget) s) :
    Word.Decodes (indices.map atTarget) s ∧ Word.InCode (after 1).toArtifact (indices.map atTarget) s := by
  induction indices generalizing s with
  | nil => exact ⟨trivial,trivial⟩
  | cons index rest ih =>
    obtain ⟨lower,upper⟩ := bounds index (List.mem_cons_self ..)
    have wordBound : index < (after 1).words.length := by rw [inline_word_count]; omega
    have decoded : Arm64.decode (s.machine.mem.readLE s.machine.pc 4) = some (atTarget index) := by
      rw [follows.1,runtime.placed index wordBound]
      have checked := target_decode index lower upper
      rw [getElem!_pos (after 1).words index wordBound] at checked
      exact checked
    have tail := ih (Word.exec (atTarget index) s) (runtime.after _ safe.1) follows.2
      (fun index member => bounds index (List.mem_cons_of_mem _ member)) safe.2
    refine ⟨⟨decoded,tail.1⟩,?_,tail.2⟩
    rw [follows.1]
    apply target_codePC s.entry.input.imageBase runtime.aligned _ index (by omega)
    have nowrap := runtime.nowrap
    rw [inline_word_count] at nowrap
    exact nowrap

theorem block_indices : (interval 1842 24).map atTarget = blockCode := by decide +kernel
theorem again_indices : [1866,1867,1868].map atTarget = againCode := by decide +kernel
theorem hit_indices : (interval 1869 6).map atTarget = hitCode := by decide +kernel
theorem branch_index : atTarget 1866 = hitBranch := by decide +kernel

theorem block_follows (base : Addr) (s : Arm64.State)
    (pc : s.pc = base+7368) : Follows atTarget base (interval 1842 24) s := by
  apply linear_follows atTarget base 1842 24 s pc
  have checked : (interval 1842 24).all (fun index => Lower.Utf8Layer.Straight (atTarget index)) = true := by decide +kernel
  exact fun index member => List.all_eq_true.mp checked index member

#print axioms fetched_of_follows
end SDscan.Split.InlineIdent.Helper
