import Validator.Showcase.Utf8Program
import Validator.Showcase.Utf8Layer
import Validator.Utf8.ByteProof

/-!
[inferred] Straight-line obligations for the frozen fragment, preserving its
register allocation and every instruction. No word-level definitions occur here.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — source-program obligations.
-/
namespace Validator.Showcase.Utf8Program
open FragmentExt Validator.Utf8

set_option linter.unusedSimpArgs false
set_option maxRecDepth 10000
set_option maxHeartbeats 4000000

def Ready (s : State) : Prop :=
  s.v h1 = high1Table ∧ s.v l1 = low1Table ∧ s.v h2 = high2Table ∧
  s.v nibble = splat 15 ∧ s.v e0 = splat 224 ∧ s.v f0 = splat 240 ∧
  s.v highBit = splat 128 ∧ s.v maxBytes = maxTable

theorem high1_eq : high1Table = Lookup.firstHigh := by decide
theorem low1_eq : low1Table = Lookup.firstLow := by decide
theorem high2_eq : high2Table = Lookup.secondHigh := by decide
theorem max_eq : maxTable = pack 8 16 (fun i => if i = 15 then 0xbf else
    if i = 14 then 0xdf else if i = 13 then 0xef else 0xff) := by decide

theorem constants_correct (f : Nat) (s : State) : ∃ t,
    FragmentExt.exec f constants s = some t ∧ t.x = s.x ∧ t.mem = s.mem ∧ Ready t ∧
    t.v prev = splat 0 ∧ t.v err = splat 0 ∧ t.v inc = splat 0 := by
  let t := (FragmentExt.exec f constants s).getD s
  refine ⟨t, ?_, ?_, ?_, ?_, ?_, ?_, ?_⟩
  all_goals simp [t, constants, FragmentExt.block, i, FragmentExt.exec,
    FragmentExt.Instr.eval, Showcase.Instr.eval, State.setV, Ready,
    h1,l1,h2,nibble,e0,f0,highBit,maxBytes,prev,err,inc]

def Protected (r : VReg) : Prop := r.val < 4 ∨ r = prev ∨ r = inc

theorem check_correct (f : Nat) (s : State) (input previous : VReg)
    (hi : input.val < 4) (hp : previous.val < 4 ∨ previous = prev) (hr : Ready s) : ∃ t,
    FragmentExt.exec f (check input previous) s = some t ∧
    t.x = s.x ∧ t.mem = s.mem ∧ Ready t ∧
    t.v err = s.v err ||| Lookup.errors (s.v previous) (s.v input) ∧
    (∀ r, Protected r → t.v r = s.v r) := by
  rcases hr with ⟨h8,h9,h10,h11,h12,h13,h14,h15⟩
  have inp : ∀ k : VReg, 4 ≤ k.val → input ≠ k := by
    intro k hk he; have := congrArg Fin.val he; omega
  have pre : ∀ k : VReg, 4 ≤ k.val → k ≠ prev → previous ≠ k := by
    intro k hk hn he
    rcases hp with hp | hp
    · have := congrArg Fin.val he; omega
    · exact hn (he.symm.trans hp)
  have i4 := inp 4 (by decide)
  have i5 := inp 5 (by decide)
  have i6 := inp 6 (by decide)
  have i7 := inp 7 (by decide)
  have i19 := inp 19 (by decide)
  have p4 := pre 4 (by decide) (by decide)
  have p5 := pre 5 (by decide) (by decide)
  dsimp [h1,l1,h2,nibble,e0,f0,highBit,maxBytes] at h8 h9 h10 h11 h12 h13 h14 h15
  let t := (FragmentExt.exec f (check input previous) s).getD s
  refine ⟨t, ?_, ?_, ?_, ?_, ?_, ?_⟩
  · simp [t, check, FragmentExt.block, FragmentExt.exec, i]
  · simp [t, check, FragmentExt.block, FragmentExt.exec, i, FragmentExt.Instr.eval,
      Showcase.Instr.eval, State.setV]
  · simp [t, check, FragmentExt.block, FragmentExt.exec, i, FragmentExt.Instr.eval,
      Showcase.Instr.eval, State.setV]
  · simp [t, check, FragmentExt.block, FragmentExt.exec, i, FragmentExt.Instr.eval,
      Showcase.Instr.eval, State.setV, Ready, h1,l1,h2,nibble,e0,f0,highBit,maxBytes,tmp,err,
      h8,h9,h10,h11,h12,h13,h14,h15]
  · simp [t, check, FragmentExt.block, FragmentExt.exec, i, FragmentExt.Instr.eval,
      Showcase.Instr.eval, State.setV, VecOp.eval, tmp,err,
      h1,l1,h2,nibble,e0,f0,highBit,maxBytes] at h8 h9 h10 h11 h12 h13 h14 h15 ⊢
    simp only [h8,h9,h10,h11,h12,h13,h14,h15, i4,i5,i6,i7,i19,p4,p5,
      ↓reduceIte, high1_eq,low1_eq,high2_eq]
    simp [Lookup.errors, Lookup.special, BitVec.and_comm, BitVec.and_assoc,
      i4,i5,i6,i7,i19,p4,p5]
    rfl
  · intro r hr
    have hn : r ≠ 4 ∧ r ≠ 5 ∧ r ≠ 6 ∧ r ≠ 7 ∧ r ≠ tmp ∧ r ≠ err := by
      have hval : r.val < 4 ∨ r.val = 16 ∨ r.val = 18 := by
        rcases hr with hh | hh | hh
        · exact Or.inl hh
        · exact Or.inr (Or.inl (congrArg Fin.val hh))
        · exact Or.inr (Or.inr (congrArg Fin.val hh))
      dsimp [tmp,err]
      refine ⟨?_,?_,?_,?_,?_,?_⟩ <;> intro he <;>
        have hv := congrArg Fin.val he <;> (try dsimp at hv) <;> omega
    simp [t, check, FragmentExt.block, FragmentExt.exec, i, FragmentExt.Instr.eval,
      Showcase.Instr.eval, State.setV, hn.1,hn.2.1,hn.2.2.1,hn.2.2.2.1,hn.2.2.2.2.1,hn.2.2.2.2.2]

def fourBytes (a b c d : V128) : List Byte :=
  Layer.bytes a ++ Layer.bytes b ++ Layer.bytes c ++ Layer.bytes d

def fourErrors (e p a b c d : V128) : V128 :=
  (((e ||| Lookup.errors p a) ||| Lookup.errors a b) ||| Lookup.errors b c) ||| Lookup.errors c d

theorem checkFour_correct (f : Nat) (s : State) (hr : Ready s) : ∃ t,
    FragmentExt.exec f checkFour s = some t ∧ t.x = s.x ∧ t.mem = s.mem ∧ Ready t ∧
    t.v err = fourErrors (s.v err) (s.v prev) (s.v 0) (s.v 1) (s.v 2) (s.v 3) ∧
    (∀ r, Protected r → t.v r = s.v r) := by
  obtain ⟨s1,hc1,hx1,hm1,hr1,he1,hp1⟩ := check_correct f s 0 prev (by decide) (Or.inr rfl) hr
  obtain ⟨s2,hc2,hx2,hm2,hr2,he2,hp2⟩ := check_correct f s1 1 0 (by decide) (Or.inl (by decide)) hr1
  obtain ⟨s3,hc3,hx3,hm3,hr3,he3,hp3⟩ := check_correct f s2 2 1 (by decide) (Or.inl (by decide)) hr2
  obtain ⟨s4,hc4,hx4,hm4,hr4,he4,hp4⟩ := check_correct f s3 3 2 (by decide) (Or.inl (by decide)) hr3
  have h0 : Protected 0 := Or.inl (by decide)
  have h1 : Protected 1 := Or.inl (by decide)
  have h2 : Protected 2 := Or.inl (by decide)
  have h3 : Protected 3 := Or.inl (by decide)
  refine ⟨s4, ?_, hx4.trans (hx3.trans (hx2.trans hx1)),
    hm4.trans (hm3.trans (hm2.trans hm1)),hr4,?_,?_⟩
  · simp [checkFour, FragmentExt.block, FragmentExt.exec, hc1,hc2,hc3,hc4]
  · simp only [he4,he3,he2,he1,hp3 2 h2,hp2 2 h2,hp1 2 h2,
      hp3 3 h3,hp2 3 h3,hp1 3 h3,hp2 1 h1,hp1 1 h1,hp1 0 h0]
    rfl
  · intro r hr; exact (hp4 r hr).trans ((hp3 r hr).trans ((hp2 r hr).trans (hp1 r hr)))

theorem four_scan (e p a b c d : V128) (bs : List Byte) :
    (Lookup.allZero (fourErrors e p a b c d) &&
      scanByte (lane d 13) (lane d 14) (lane d 15) bs) =
    (Lookup.allZero e && scanByte (lane p 13) (lane p 14) (lane p 15)
      (fourBytes a b c d ++ bs)) := by
  simp only [fourErrors, Utf8Layer.zero_or, Bool.and_assoc]
  rw [block_scan,block_scan,block_scan,block_scan]
  simp only [fourBytes, List.append_assoc]

end Validator.Showcase.Utf8Program
