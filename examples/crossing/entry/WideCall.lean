-- @ref LLP 0050.001.008#what-would-count-as-evidence
import ReplaceCall
import CarryValues
namespace ArmBlock.Link
open Laser.Portable

theorem Leaf.excludes {cells a s t p log} (h : Leaf cells a s t log) (denied : ¬ cells p) :
    t.mem p = s.mem p := by
  have stable (w : Writes) (m : Memory) (ok : ∀ q x, (q,x) ∈ w → cells q) :
      applyWrites m w p = m p := by
    induction w generalizing m with
    | nil => rfl
    | cons z w ih =>
      obtain ⟨q,x⟩ := z
      have ne : p ≠ q := fun e => denied (e.symm ▸ ok q x (.head _))
      rw [applyWrites,ih _ (fun r v h => ok r v (.tail _ h))]
      simp [update,ne]
  cases h with
  | @narrow e _ _ _ _ _ live _ _ _ =>
    have ne : p ≠ e.output := by rintro rfl; exact denied live
    simp [Cpu.back,update,ne]
  | @wide e w x _ _ _ _ _ _ _ _ _ ok lo hi _ _ _ _ _ _ _ _ _ =>
    have left : p ≠ e.output := by rintro rfl; exact denied lo
    have right : p ≠ e.output+4 := by rintro rfl; exact denied hi
    simp [Cpu.back,Edit.pairW,applyWrites,update,left,right,stable log s.mem ok]

namespace WideTrial
-- Synthetic word lists. A post-indexed write advances x2 from 508
-- to the output at 512. Only the second sequence copies x1 to x9.
def base : LinkedEntry := {mainEntry with origin:=4096,gpr:=[0,2],words:=[0xb8004441,0xf9000041,0x52800000,0xd65f03c0]}
def other (store : Nat) : LinkedEntry := {mainEntry with origin:=8192,gpr:=[0,2,9],words:=[0xaa0103e9,0xb8004449,0x52800000,store,0xd65f03c0]}
def target := other 0xf9000049
def cells : Area := fun p => p = 508 ∨ p = 512 ∨ p = 516
def input : Cpu :=
  ⟨⟨fun i => if i = 1 then 4294967303 else if i = 2 then 508 else 0,
    fun _ => ⟨0,0,0,0⟩,⟨false,false⟩,none⟩,fun _ => some 42,2048,none⟩

theorem matchesBoth : Values.Certifies base.words target.words := by
  refine ⟨⟨fun _ _ => false,fun _ _ _ _ => False⟩,?_,?_⟩
  · intro _ _ _ _ h
    contradiction
  intro s
  have low (x : Nat) : W (X x) = W x :=
    Nat.mod_mod_of_dvd x (by decide : 4294967296 ∣ 18446744073709551616)
  have high (x : Nat) : X (X x) = X x := Nat.mod_mod _ _
  refine ⟨12,?_⟩
  value_path

theorem changed :
    ∃ t, Leaf cells target input t [(508,7)] ∧ t.mem 508 = some 7 ∧ t.mem 512 = some 7 ∧
      t.mem 516 = some 1 ∧ t.mem 520 = some 42 ∧ t.regs.r 0 = 0 := by
  let e : Env := ⟨base.origin,fun _ => none,512⟩
  let s := input.regs.set 2 512
  let u := ({s with result := some 4294967303} : State).set 0 0
  let m := applyWrites (applyWrites input.mem [(508,7)]) (Edit.pairW 512 4294967303 1)
  have old : Leaf cells base input (input.back u m) [(508,7)] := by
    refine .wide (e:=e) (w:=[(508,7)]) (x:=4294967303) (pc:=1) (t:=s)
      (d:=1) (b:=2) (off:=.plus 0) (k:=3) rfl ⟨rfl,fun _ _ h => by contradiction⟩
      ?_ (.inr (.inl rfl)) (.inr (.inr rfl)) ?_ ?_ rfl rfl rfl rfl ?_ rfl rfl
    · intro p x h
      simp at h
      exact .inl h.1
    · simp [Edit.SlotFor,e]
    · exact .storePost (d:=1) (a:=2) (off:=.plus 4) (w:=[]) rfl rfl (by decide +kernel)
        (by decide +kernel) .same
    · exact .plain (op:=.act (.mov 0 0)) rfl rfl .same
  obtain ⟨v,h,zero,_⟩ := old.replace matchesBoth (by decide +kernel)
  exact ⟨_,h,rfl,rfl,rfl,h.excludes (by unfold cells; decide),zero⟩

-- Even an alternative execution yielding these three changed values
-- must have authority for the edit and both halves of the result.
theorem permissions {t : Cpu} {a : Area} {log : Writes} (h : Leaf a target input t log)
    (edited : t.mem 508 = some 7) (low : t.mem 512 = some 7) (high : t.mem 516 = some 1) :
    a 508 ∧ a 512 ∧ a 516 := by
  have needed {p x} (write : t.mem p = some x) (diff : x ≠ 42) : a p := by
    apply Classical.byContradiction
    intro missing
    exact diff (Option.some.inj (write.symm.trans (h.excludes missing)))
  exact ⟨needed edited (by decide),needed low (by decide),needed high (by decide)⟩

example : ¬ Values.start base.words (other 0xb9000049).words
    ⟨fun _ _ => false,fun _ _ _ _ => False⟩ 12 false 0 input.regs 0 input.regs := by
  value_path

#print axioms changed
#print axioms permissions
end WideTrial
end ArmBlock.Link
