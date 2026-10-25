import Validator.Lower.Utf8Iteration
import Validator.Lower.Utf8Execution

/-!
[inferred] Whole-function path composition uses the proved bottom-loop rule.
Its only source-level facts are termination and the scalar cursor invariant.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — composition to function return.
-/
namespace Validator.Lower.Utf8Lower
open Showcase Showcase.Utf8Program
open Utf8Layer
set_option maxRecDepth 16384
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def guardCond : Cond := ⟨.eq,0,.reg 3⟩

theorem guard_test (a : Args) (hn : a.src.toNat+a.n+64 ≤ 2^64)
    (j : Nat) (s : Showcase.State) (h : Cursor a j s) :
    guardCond.eval s = decide (j = a.n/64) := by
  simp only [guardCond, Showcase.Cond.eval, Showcase.Arg.eval, h.2.1,h.2.2, BEq.beq]
  apply Bool.eq_iff_iff.mpr
  simp only [decide_eq_true_eq]
  rw [← BitVec.toNat_inj,cursor_nat a hn j h.1,cursor_nat a hn (a.n/64) (by omega)]
  omega

theorem loop_path (a : Args) (base : Addr) (hn : (imageRegion base).NoWrap)
    (hdata : a.src.toNat+a.n+64 ≤ 2^64)
    (f : Nat) (s : Arm64.State) (t : Showcase.State)
    (hpc : s.pc = point base 16) (hp : Utf8Layer.Pools pool 196 base s.mem)
    (j : Nat) (hj : j < a.n/64) (hcur : Cursor a j (Utf8Layer.view s)) (hf : a.n/64-j ≤ f)
    (he : FragmentExt.exec f (.doWhile loopCond loopBody) (Utf8Layer.view s) = some t) :
    ∃ xs, Utf8Layer.view (execList xs s) = t ∧ (execList xs s).pc = point base 104 ∧
      xs.length ≤ 88*f ∧ Utf8Layer.Certified (Good a base) xs s ∧
      Cursor a (a.n/64) (Utf8Layer.view (execList xs s)) := by
  let I := fun u : Arm64.State => ∃ k, k < a.n/64 ∧ Cursor a k (Utf8Layer.view u) ∧
    Utf8Layer.Pools pool 196 base u.mem
  have body : ∀ u, u.pc = point base 16 → I u → ∃ xs,
      Utf8Layer.view (execList xs u) = Utf8Layer.eval loopBody (Utf8Layer.view u) ∧
      (execList xs u).pc = (if loopCond.eval (Utf8Layer.eval loopBody (Utf8Layer.view u)) then point base 16 else point base 104) ∧
      xs.length ≤ 88 ∧ Utf8Layer.Certified (Good a base) xs u ∧
      (loopCond.eval (Utf8Layer.eval loopBody (Utf8Layer.view u)) = true → I (execList xs u)) := by
    intro u upc ⟨k,hk,hc,hp⟩
    obtain ⟨xs,hv,hpc,hlen,hg⟩ := iteration_path a base hn hdata u upc hp k hk hc
    refine ⟨xs,hv,?_,hlen,hg,?_⟩
    · cases hh : loopCond.eval (Utf8Layer.eval loopBody (Utf8Layer.view u)) <;> simpa only [hh,Bool.false_eq_true,↓reduceIte] using hpc
    · intro hcontinue
      have hnext : Cursor a (k+1) (Utf8Layer.view (execList xs u)) := by
        rw [hv]
        exact loop_cursor a k (Utf8Layer.view u) hc hk
      have hh := loop_test a hdata (k+1) (Utf8Layer.view (execList xs u)) hnext
      have hlt : k+1 < a.n/64 := by
        rw [hv,hcontinue] at hh
        exact of_decide_eq_true hh.symm
      have hm : (execList xs u).mem = u.mem := by
        change (Utf8Layer.view (execList xs u)).mem = (Utf8Layer.view u).mem
        rw [hv,(loop_scalars (Utf8Layer.view u)).2.2.2]
      exact ⟨k+1,hlt,hnext,by rw [hm]; exact hp⟩
  obtain ⟨xs,hv,hpc,hlen,hg⟩ := Utf8Layer.bottom_loop (Good a base) I
    (point base 16) (point base 104) 88 loopCond loopBody loop_simple body f s t
    hpc ⟨j,hj,hcur,hp⟩ he
  obtain ⟨v,hev,hvcur⟩ := source_loop a hdata f j (Utf8Layer.view s) hcur hj hf
  have htv : t = v := Option.some.inj (he.symm.trans hev)
  refine ⟨xs,hv,hpc,hlen,hg,?_⟩
  rw [hv,htv]
  exact hvcur

theorem tail_path (a : Args) (base : Addr) (hn : (imageRegion base).NoWrap)
    (hdata : a.src.toNat+a.n+64 ≤ 2^64) (f : Nat)
    (s : Arm64.State) (t : Showcase.State) (hpc : s.pc = point base 104)
    (hp : Utf8Layer.Pools pool 196 base s.mem) (hcur : Cursor a (a.n/64) (Utf8Layer.view s))
    (he : FragmentExt.exec f tail (Utf8Layer.view s) = some t) :
    ∃ xs, Utf8Layer.view (execList xs s) = t ∧ (execList xs s).pc = point base 195 ∧
      xs.length = 91 ∧ Utf8Layer.Certified (Good a base) xs s := by
  let xs := codeAt 104 91
  have hs := block_sim base 104 91 tail block_linear.2.2.2.2 (by decide)
    block_layouts.2.2.2.2 block_sizes.2.2.2.2 s hpc hp
  have ht : Utf8Layer.eval tail (Utf8Layer.view s) = t := Option.some.inj
    ((Utf8Layer.simple_exec tail (by decide) f (Utf8Layer.view s)).symm.trans he)
  refine ⟨xs,hs.1.trans ht,hs.2.1,by decide,?_⟩
  apply buffer_block_safe a base hn hdata 104 87 (by decide) (by decide) s (a.n/64) hcur.1 hcur.2.1
  exact block_locations base 104 91 (by decide) (by decide) s hpc

theorem function_path (a : Args) (base : Addr) (s : Arm64.State) (t : Showcase.State)
    (hpc : s.pc = base) (hn : (imageRegion base).NoWrap)
    (hdata : a.src.toNat+a.n+64 ≤ 2^64)
    (hp : Utf8Layer.Pools pool 196 base s.mem)
    (h0 : s.x 0 = a.src) (h1 : s.x 1 = BitVec.ofNat 64 a.n)
    (he : FragmentExt.exec (a.n/64+1) program (Utf8Layer.view s) = some t) :
    ∃ xs, Utf8Layer.view (execList xs s) = t ∧ (execList xs s).pc = point base 195 ∧
      xs.length ≤ 88*(a.n/64+1)+107 ∧ Utf8Layer.Certified (Good a base) xs s := by
  let pre := codeAt 0 14
  let sc := execList pre s
  have spc : s.pc = point base 0 := by simpa [point] using hpc
  have ss := block_sim base 0 14 setup block_linear.1 (by decide)
    block_layouts.1 block_sizes.1 s spc hp
  have scpc : sc.pc = point base 14 := ss.2.1
  have scview : Utf8Layer.view sc = Utf8Layer.eval setup (Utf8Layer.view s) := ss.1
  have scur : Cursor a 0 (Utf8Layer.view sc) := by
    rw [scview]
    exact setup_cursor a (Utf8Layer.view s) hdata h0 h1
  have sg : Utf8Layer.Certified (Good a base) pre s :=
    image_only_path a base hn pre s (block_locations base 0 14 (by decide) (by decide) s spc) (by decide)
  have se : FragmentExt.exec (a.n/64+1) setup (Utf8Layer.view s) = some (Utf8Layer.view sc) := by
    rw [Utf8Layer.simple_exec setup (by decide),scview]
  rw [program_decomposition,exec_seq,se,Option.bind_some,exec_seq,fullBlocks_exec] at he
  change ((if guardCond.eval (Utf8Layer.view sc) then some (Utf8Layer.view sc) else
    FragmentExt.exec (a.n/64+1) (.doWhile loopCond loopBody) (Utf8Layer.view sc)).bind
      (FragmentExt.exec (a.n/64+1) tail)) = some t at he
  let head := Utf8Layer.latch guardCond 14 104
  let g := execList head sc
  have gv : Utf8Layer.view g = Utf8Layer.view sc := (Utf8Layer.latch_correct base guardCond 14 104 sc scpc).1
  have gm : g.mem = s.mem := by
    change (Utf8Layer.view g).mem = (Utf8Layer.view s).mem
    rw [gv,scview]
    rfl
  have gp := (Utf8Layer.latch_correct base guardCond 14 104 sc scpc).2
  have gg : Utf8Layer.Certified (Good a base) head sc :=
    latch_good a base hn guardCond 14 104 (by decide) sc scpc
  cases hc : guardCond.eval (Utf8Layer.view sc)
  · simp only [hc,Bool.false_eq_true,↓reduceIte] at he
    have gpc : g.pc = point base 16 := by simpa only [hc,Bool.false_eq_true,↓reduceIte] using gp
    have gcur : Cursor a 0 (Utf8Layer.view g) := by rw [gv]; exact scur
    have hq : 0 < a.n/64 := by
      have hh := guard_test a hdata 0 (Utf8Layer.view sc) scur
      rw [hc] at hh
      have : ¬0 = a.n/64 := of_decide_eq_false hh.symm
      omega
    cases hl : FragmentExt.exec (a.n/64+1) (.doWhile loopCond loopBody) (Utf8Layer.view sc) with
    | none => simp [hl] at he
    | some v =>
      have hv : FragmentExt.exec (a.n/64+1) (.doWhile loopCond loopBody) (Utf8Layer.view g) = some v := by rw [gv,hl]
      obtain ⟨ls,lv,lpc,llen,lg,lcur⟩ := loop_path a base hn hdata (a.n/64+1) g v gpc (by rw [gm]; exact hp) 0 hq gcur (by omega) hv
      let u := execList ls g
      have um : u.mem = s.mem := (path_keeps base ls g
        (Utf8Layer.certified_mono _ _ ls g lg (by intros i t h; exact h.1))).2.trans gm
      have htail : FragmentExt.exec (a.n/64+1) tail (Utf8Layer.view u) = some t := by
        rw [lv]
        simpa only [hl,Option.bind_some] using he
      obtain ⟨ts,tv,tpc,tlen,tg⟩ := tail_path a base hn hdata _ u t lpc (by rw [um]; exact hp) lcur htail
      let xs := pre ++ head ++ ls ++ ts
      have hx : execList xs s = execList ts u := by simp only [xs,u,g,sc,execList_append]
      refine ⟨xs,by rw [hx]; exact tv,by rw [hx]; exact tpc,?_,?_⟩
      · have pl : pre.length = 14 := by decide
        have hlen : head.length = 2 := rfl
        simp only [xs,List.length_append,pl,hlen,tlen]
        omega
      · simp only [xs,Utf8Layer.certified_append,execList_append]
        exact ⟨⟨⟨sg,gg⟩,lg⟩,tg⟩
  · simp only [hc,↓reduceIte,Option.bind_some] at he
    have gpc : g.pc = point base 104 := by simpa only [hc,↓reduceIte] using gp
    have hz : a.n/64 = 0 := by
      have hh := guard_test a hdata 0 (Utf8Layer.view sc) scur
      rw [hc] at hh
      exact (of_decide_eq_true hh.symm).symm
    have gcur : Cursor a (a.n/64) (Utf8Layer.view g) := by rw [gv,hz]; exact scur
    have htail : FragmentExt.exec (a.n/64+1) tail (Utf8Layer.view g) = some t := by rw [gv]; exact he
    obtain ⟨ts,tv,tpc,tlen,tg⟩ := tail_path a base hn hdata _ g t gpc (by rw [gm]; exact hp) gcur htail
    let xs := pre ++ head ++ ts
    have hx : execList xs s = execList ts g := by simp only [xs,g,sc,execList_append]
    refine ⟨xs,by rw [hx]; exact tv,by rw [hx]; exact tpc,?_,?_⟩
    · have pl : pre.length = 14 := by decide
      have hlen : head.length = 2 := rfl
      simp only [xs,List.length_append,pl,hlen,tlen]
      omega
    · simp only [xs,Utf8Layer.certified_append,execList_append]
      exact ⟨⟨sg,gg⟩,tg⟩

#print axioms function_path
end Validator.Lower.Utf8Lower
