import Validator.Lower.Utf8Safety

/-!
[inferred] One loop iteration chooses an image arm, then one of the two generic
duplicated latches. Static certificates connect each instruction to its word index.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — local paths through the frozen image.
-/
namespace Validator.Lower.Utf8Lower
open Showcase Showcase.Utf8Program
open Utf8Layer
set_option maxRecDepth 16384
set_option maxHeartbeats 500000
set_option backward.isDefEq.respectTransparency false

theorem block_sim (base : Addr) (pc count : Nat) (p : FragmentExt.Stmt)
    (hl : Utf8Layer.Linear p = true) (hs : Utf8Layer.Simple p = true)
    (hc : Utf8Layout.lower pool 196 pc p = .ok (codeAt pc count))
    (hz : Utf8Layout.size p = count) (s : Arm64.State)
    (hpc : s.pc = point base pc) (hp : Utf8Layer.Pools pool 196 base s.mem) :
    Utf8Layer.view (execList (codeAt pc count) s) = Utf8Layer.eval p (Utf8Layer.view s) ∧
      (execList (codeAt pc count) s).pc = point base (pc+count) ∧
      (execList (codeAt pc count) s).mem = s.mem := by
  obtain ⟨he,hp,hm,_⟩ := Utf8Layer.linear_simulation pool 196 pc base p hl _ hc 0 s hpc hp
  refine ⟨Option.some.inj (he.symm.trans (Utf8Layer.simple_exec p hs 0 (Utf8Layer.view s))),?_,hm⟩
  simpa only [hz] using hp

theorem latch_good (a : Args) (base : Addr) (hn : (imageRegion base).NoWrap)
    (c : Cond) (pc back : Nat)
    (hl : Utf8Layer.Segment instructions pc (Utf8Layer.latch c pc back))
    (s : Arm64.State) (hpc : s.pc = point base pc) :
    Utf8Layer.Certified (Good a base) (Utf8Layer.latch c pc back) s := by
  apply image_only_path a base hn
  · exact pair_locations base pc _ _ hl rfl s hpc
  · simp [Utf8Layer.latch, NoBuffer, Utf8Layout.cmp]

theorem singleton_good (a : Args) (base : Addr) (hn : (imageRegion base).NoWrap)
    (pc : Nat) (i : Arm64.Instr) (hi : NoBuffer i = true)
    (hl : Utf8Layer.Segment instructions pc [i])
    (s : Arm64.State) (hpc : s.pc = point base pc) :
    Utf8Layer.Certified (Good a base) [i] s := by
  exact image_only_path a base hn _ s
    (Utf8Layer.singleton_path instructions base pc i hl s hpc) (by simpa using hi)

theorem duplicated_good (a : Args) (base : Addr) (hn : (imageRegion base).NoWrap)
    (c : Cond) (pc back exit : Nat) (extra : Bool)
    (hl : Utf8Layer.Segment instructions pc (Utf8Layer.latch c pc back))
    (hb : extra = true → Utf8Layer.Segment instructions (pc+2)
      [.branch false (Utf8Layout.offset (pc+2) exit)])
    (s : Arm64.State) (hpc : s.pc = point base pc) :
    Utf8Layer.Certified (Good a base) (Utf8Layer.duplicatedLatch c pc back exit extra s) s := by
  rw [Utf8Layer.duplicatedLatch,Utf8Layer.certified_append]
  refine ⟨latch_good a base hn c pc back hl s hpc,?_⟩
  split
  next h =>
    have hh : extra = true ∧ c.eval (Utf8Layer.view s) = false := by simpa using h
    apply singleton_good a base hn (pc+2) _ rfl (hb hh.1)
    have hp := (Utf8Layer.latch_correct base c pc back s hpc).2
    simpa only [hh.2,Bool.false_eq_true,↓reduceIte] using hp
  next => trivial

theorem iteration_path (a : Args) (base : Addr) (hn : (imageRegion base).NoWrap)
    (hdata : a.src.toNat+a.n+64 ≤ 2^64)
    (s : Arm64.State) (hpc : s.pc = point base 16)
    (hp : Utf8Layer.Pools pool 196 base s.mem)
    (j : Nat) (hj : j < a.n/64) (hcur : Cursor a j (Utf8Layer.view s)) :
    ∃ xs, Utf8Layer.view (execList xs s) = Utf8Layer.eval loopBody (Utf8Layer.view s) ∧
      (execList xs s).pc = point base (if loopCond.eval (Utf8Layer.eval loopBody (Utf8Layer.view s)) then 16 else 104) ∧
      xs.length ≤ 88 ∧ Utf8Layer.Certified (Good a base) xs s := by
  let pre := codeAt 16 9
  generalize hpDef : execList pre s = p
  have psim := block_sim base 16 9 loopPre block_linear.2.1 (by decide)
    block_layouts.2.1 block_sizes.2.1 s hpc hp
  change Utf8Layer.view (execList pre s) = Utf8Layer.eval loopPre (Utf8Layer.view s) ∧
    (execList pre s).pc = point base 25 ∧ (execList pre s).mem = s.mem at psim
  rw [hpDef] at psim
  have ppc : p.pc = point base 25 := psim.2.1
  have pview : Utf8Layer.view p = Utf8Layer.eval loopPre (Utf8Layer.view s) := psim.1
  have pgood : Utf8Layer.Certified (Good a base) pre s := by
    apply buffer_block_safe a base hn hdata 16 5 (by decide) (by decide) s j hcur.1 hcur.2.1
    exact block_locations base 16 9 (by decide) (by decide) s hpc
  let test : Arm64.Instr := .testBranch true (Utf8Layout.xr 2) 7 (Utf8Layout.offset 25 31)
  generalize hbDef : Arm64.exec test p = b
  have bview : Utf8Layer.view b = Utf8Layer.view p := by rw [←hbDef]; rfl
  have bmem : b.mem = s.mem := by rw [←hbDef]; exact psim.2.2
  have htest : execList [test] p = b := hbDef
  have bgood : Utf8Layer.Certified (Good a base) [test] p :=
    singleton_good a base hn 25 test rfl (by decide) p ppc
  have bpc : b.pc = point base (if ((Utf8Layer.view p).x 2).getLsbD 7 then 31 else 26) := by
    rw [←hbDef]
    simpa only [show (7 : Fin 64).val = 7 from rfl] using
      Utf8Layer.testBranch_pc base 25 31 2 ⟨7,by decide⟩ p ppc
  have hbody : Utf8Layer.eval loopBody (Utf8Layer.view s) =
      if ((Utf8Layer.view p).x 2).getLsbD 7 then Utf8Layer.eval nonascii (Utf8Layer.view b) else Utf8Layer.eval ascii (Utf8Layer.view b) := by
    rw [loop_decomposition]
    change (if ((Utf8Layer.eval loopPre (Utf8Layer.view s)).x 2).getLsbD 7 then
      Utf8Layer.eval nonascii (Utf8Layer.eval loopPre (Utf8Layer.view s)) else Utf8Layer.eval ascii (Utf8Layer.eval loopPre (Utf8Layer.view s))) = _
    rw [←pview,bview]
  cases ht : ((Utf8Layer.view p).x 2).getLsbD 7
  · have bp : b.pc = point base 26 := by simpa only [ht,Bool.false_eq_true,↓reduceIte] using bpc
    let arm := codeAt 26 2
    generalize hvDef : execList arm b = v
    have vsim := block_sim base 26 2 ascii block_linear.2.2.1 (by decide)
      block_layouts.2.2.1 block_sizes.2.2.1 b bp (by rw [bmem]; exact hp)
    change Utf8Layer.view (execList arm b) = Utf8Layer.eval ascii (Utf8Layer.view b) ∧
      (execList arm b).pc = point base 28 ∧ (execList arm b).mem = b.mem at vsim
    rw [hvDef] at vsim
    have vpc : v.pc = point base 28 := vsim.2.1
    have vview : Utf8Layer.view v = Utf8Layer.eval loopBody (Utf8Layer.view s) := by
      rw [hbody,ht]; exact vsim.1
    have vgood : Utf8Layer.Certified (Good a base) arm b :=
      image_only_path a base hn arm b (block_locations base 26 2 (by decide) (by decide) b bp) (by decide)
    let ls := Utf8Layer.duplicatedLatch loopCond 28 16 104 true v
    have lsim := Utf8Layer.duplicated_latch_correct base loopCond 28 16 104 true (by decide) v vpc
    change Utf8Layer.view (execList ls v) = Utf8Layer.view v ∧
      (execList ls v).pc = point base (if loopCond.eval (Utf8Layer.view v) then 16 else 104) ∧
      ls.length ≤ 3 at lsim
    have lgood : Utf8Layer.Certified (Good a base) ls v :=
      duplicated_good a base hn loopCond 28 16 104 true (by decide) (by intro _; decide) v vpc
    let xs := pre ++ [test] ++ arm ++ ls
    have hx : execList xs s = execList ls v := by
      dsimp only [xs]
      rw [execList_append,execList_append,execList_append]
      rw [hpDef,htest,hvDef]
    refine ⟨xs,?_,?_,?_,?_⟩
    · rw [hx,lsim.1,vview]
    · rw [hx,lsim.2.1,vview]
    · have hpre : pre.length = 9 := by decide
      have harm : arm.length = 2 := by decide
      have hh := lsim.2.2
      simp only [xs,List.length_append,List.length_cons,List.length_nil,hpre,harm]
      omega
    · simp only [xs,Utf8Layer.certified_append, execList_append,hpDef,htest,hvDef]
      exact ⟨⟨⟨pgood,bgood⟩,vgood⟩,lgood⟩
  · have bp : b.pc = point base 31 := by simpa only [ht,↓reduceIte] using bpc
    let arm := codeAt 31 71
    generalize hvDef : execList arm b = v
    have vsim := block_sim base 31 71 nonascii block_linear.2.2.2.1 (by decide)
      block_layouts.2.2.2.1 block_sizes.2.2.2.1 b bp (by rw [bmem]; exact hp)
    change Utf8Layer.view (execList arm b) = Utf8Layer.eval nonascii (Utf8Layer.view b) ∧
      (execList arm b).pc = point base 102 ∧ (execList arm b).mem = b.mem at vsim
    rw [hvDef] at vsim
    have vpc : v.pc = point base 102 := vsim.2.1
    have vview : Utf8Layer.view v = Utf8Layer.eval loopBody (Utf8Layer.view s) := by
      rw [hbody,ht]; exact vsim.1
    have vgood : Utf8Layer.Certified (Good a base) arm b :=
      image_only_path a base hn arm b (block_locations base 31 71 (by decide) (by decide) b bp) (by decide)
    let ls := Utf8Layer.duplicatedLatch loopCond 102 16 104 false v
    have lsim := Utf8Layer.duplicated_latch_correct base loopCond 102 16 104 false (by intro _; rfl) v vpc
    change Utf8Layer.view (execList ls v) = Utf8Layer.view v ∧
      (execList ls v).pc = point base (if loopCond.eval (Utf8Layer.view v) then 16 else 104) ∧
      ls.length ≤ 3 at lsim
    have lgood : Utf8Layer.Certified (Good a base) ls v :=
      duplicated_good a base hn loopCond 102 16 104 false (by decide) (by intro h; contradiction) v vpc
    let xs := pre ++ [test] ++ arm ++ ls
    have hx : execList xs s = execList ls v := by
      dsimp only [xs]
      rw [execList_append,execList_append,execList_append]
      rw [hpDef,htest,hvDef]
    refine ⟨xs,?_,?_,?_,?_⟩
    · rw [hx,lsim.1,vview]
    · rw [hx,lsim.2.1,vview]
    · have hpre : pre.length = 9 := by decide
      have harm : arm.length = 71 := by decide
      have hh := lsim.2.2
      simp only [xs,List.length_append,List.length_cons,List.length_nil,hpre,harm]
      omega
    · simp only [xs,Utf8Layer.certified_append, execList_append,hpDef,htest,hvDef]
      exact ⟨⟨⟨pgood,bgood⟩,vgood⟩,lgood⟩

#print axioms iteration_path
end Validator.Lower.Utf8Lower
