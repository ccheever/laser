import Validator.Lower.Utf8Contract
import Validator.Lower.Utf8LayerPaths

/-!
[inferred] These are decomposition certificates for the unchanged program and
image. The instruction rules and structured loop rule live in Utf8Layer modules.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — image-specific obligations.
-/
namespace Validator.Lower.Utf8Lower
open Showcase Showcase.Utf8Program
open Utf8Layer
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option cbv.maxSteps 1000000
set_option backward.isDefEq.respectTransparency false

def codeAt (pc count : Nat) : List Arm64.Instr := (instructions.drop pc).take count

def setup : FragmentExt.Stmt := FragmentExt.block [constants,
  .inst (.andImm 3 1 ⟨57,58⟩), FragmentExt.i (.bin .add 3 0 (.reg 3)),
  .inst (.andImm 1 1 ⟨5,0⟩)]

def loopPre : FragmentExt.Stmt := FragmentExt.block [loads,
  FragmentExt.i (.vbin .or 4 0 1), FragmentExt.i (.vbin .or 5 2 3),
  FragmentExt.i (.vbin .or 4 4 5), .inst (.umax 4 4), .inst (.fmov32 2 4)]

def tail : FragmentExt.Stmt := FragmentExt.block [loads, tailMasks, checkFour, finish]

theorem exec_seq (f : Nat) (a b : FragmentExt.Stmt) (s : Showcase.State) :
    FragmentExt.exec f (.seq a b) s = (FragmentExt.exec f a s).bind (FragmentExt.exec f b) := by
  rw [FragmentExt.exec]

theorem exec_seq_fun (f : Nat) (a b : FragmentExt.Stmt) :
    FragmentExt.exec f (.seq a b) = fun s => (FragmentExt.exec f a s).bind (FragmentExt.exec f b) := by
  funext s
  rw [exec_seq]

theorem exec_skip (f : Nat) (s : Showcase.State) : FragmentExt.exec f .skip s = some s := by
  rw [FragmentExt.exec]

theorem program_decomposition (f : Nat) (s : Showcase.State) :
    FragmentExt.exec f program s = FragmentExt.exec f (.seq setup (.seq fullBlocks tail)) s := by
  simp only [program, setup, tail, FragmentExt.block, List.foldr, exec_seq_fun, exec_skip,
    Option.bind_assoc, Option.bind_some, Option.bind_fun_some]

theorem loop_decomposition : loopBody = .seq loopPre (.bitIf 2 7 nonascii ascii) := rfl

theorem block_layouts :
    Utf8Layout.lower pool 196 0 setup = .ok (codeAt 0 14) ∧
    Utf8Layout.lower pool 196 16 loopPre = .ok (codeAt 16 9) ∧
    Utf8Layout.lower pool 196 26 ascii = .ok (codeAt 26 2) ∧
    Utf8Layout.lower pool 196 31 nonascii = .ok (codeAt 31 71) ∧
    Utf8Layout.lower pool 196 104 tail = .ok (codeAt 104 91) := by
  refine ⟨?_,?_,?_,?_,?_⟩ <;> cbv

theorem block_linear : Utf8Layer.Linear setup = true ∧ Utf8Layer.Linear loopPre = true ∧
    Utf8Layer.Linear ascii = true ∧ Utf8Layer.Linear nonascii = true ∧
    Utf8Layer.Linear tail = true := by decide

theorem block_sizes : Utf8Layout.size setup = 14 ∧ Utf8Layout.size loopPre = 9 ∧
    Utf8Layout.size ascii = 2 ∧ Utf8Layout.size nonascii = 71 ∧ Utf8Layout.size tail = 91 := by decide

theorem codeAt_segment (pc count : Nat) (h : pc+count ≤ instructions.length) :
    Utf8Layer.Segment instructions pc (codeAt pc count) := by
  intro j
  have hlen : (codeAt pc count).length = count := by
    simp only [codeAt, List.length_take, List.length_drop]
    omega
  have hj : j.val < count := Nat.lt_of_lt_of_le j.isLt (Nat.le_of_eq hlen)
  refine ⟨⟨pc+j.val,by omega⟩,rfl,?_⟩
  change instructions[pc+j.val] = ((instructions.drop pc).take count)[j.val]'((by simpa only [codeAt] using j.isLt))
  simp only [List.getElem_take, List.getElem_drop]

theorem pool_length : pool.length = 12 := by decide

theorem pool_words : ∀ j : Fin 12, ∀ k : Fin 4,
    words[196+4*j.val+k.val]'(by have := j.isLt; have := k.isLt; change _ < 244; omega) =
      (pool[j.val]'(by rw [pool_length]; exact j.isLt)).extractLsb' (32*k.val) 32 := by decide

theorem pool_placed (m : Mem) (base : Addr) (hp : Placed m base) :
    Utf8Layer.Pools pool 196 base m := by
  have all : ∀ j : Fin 12, m.readLE (point base (196+4*j.val)) 16 =
      pool[j.val]'(by rw [pool_length]; exact j.isLt) := by
    intro j
    apply Lower.readLE16_of_words
    intro k hk
    rw [show point base (196+4*j.val) + BitVec.ofNat 64 (4*k) =
      point base (196+4*j.val+k) by simp [point, Nat.mul_add, BitVec.ofNat_add, BitVec.add_assoc]]
    unfold point
    rw [hp (196+4*j.val+k) (by have := j.isLt; change _ < 244; omega)]
    exact pool_words j ⟨k,hk⟩
  intro v hv
  have hj := List.findIdx_lt_length_of_exists (p := fun x => x == v) ⟨v,hv,by simp⟩
  have he : pool[pool.findIdx (· == v)] = v := by
    exact of_decide_eq_true (List.findIdx_getElem (w := hj))
  have hj12 : pool.findIdx (· == v) < 12 := by simpa [pool] using hj
  simpa only [he] using all ⟨pool.findIdx (· == v),hj12⟩

theorem loop_scalars (s : Showcase.State) :
    (Utf8Layer.eval loopBody s).x 0 = s.x 0 + 64 ∧
    (Utf8Layer.eval loopBody s).x 1 = s.x 1 ∧ (Utf8Layer.eval loopBody s).x 3 = s.x 3 ∧
    (Utf8Layer.eval loopBody s).mem = s.mem := by
  rw [loop_decomposition]
  simp only [Utf8Layer.eval]
  split <;> exact ⟨rfl,rfl,rfl,rfl⟩

theorem loop_simple : Utf8Layer.Simple loopBody = true := by decide

#print axioms block_layouts
#print axioms pool_placed
end Validator.Lower.Utf8Lower
