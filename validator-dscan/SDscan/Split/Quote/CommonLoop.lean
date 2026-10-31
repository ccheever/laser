import SDscan.Split.Quote.CommonHit
import SDscan.Split.Quote.LocalLoop

/-! [inferred] The scan-loop relation allows different code bytes and dead
temporary values. A zero-mask backedge preserves the logical end, source
descriptor, open-quote state and caller frame needed by either continuation.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — maintain the contextual quote-scan relation.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

structure ScanRelation (run : Run 2) (s t : Arm64.State) : Prop where
  memory : CommonMemory run.a s.mem t.mem
  stack : s.sp = t.sp
  pc : t.pc = s.pc+2916
  gp : ∀ r : Fin 31, r.val ∉ [0,1,4,8,22] → s.x r = t.x r
  vectors : ∀ r : Fin 32, 6 ≤ r.val → s.v r = t.v r
  pointer : sourcePointer s = t.x 1
  source : t.x 1 = run.a.source
  limit : (t.x 9).toNat ≤ run.a.n
  frame : s.x 6 = run.a.frames
  openQuote : s.x 21 = 0#64
  quote : t.v 1 = splat 34
  escape : t.v 2 = splat 92
  lf : t.v 3 = splat 10

theorem ScanRelation.cursor_bound (run : Run 2) (s t : Arm64.State) (related : ScanRelation run s t)
    (inside : s.x 11 < s.x 9) : (t.x 11).toNat ≤ run.a.n := by
  have cursor := related.gp 11 (by decide)
  have limit := related.gp 9 (by decide)
  rw [cursor,limit,BitVec.lt_def] at inside
  have bound := related.limit
  omega

theorem ScanRelation.more (run : Run 2) (s t : Arm64.State) (related : ScanRelation run s t)
    (zero : (execList classify t).x 0 = 0#64)
    (inside : (t.x 11).toNat+16 < (t.x 9).toNat) :
    ScanRelation run (execList (ordinaryRun 16) s) (execList (classify++advance) t) := by
  have cursor := related.gp 11 (by decide)
  have limit := related.gp 9 (by decide)
  have bound : (t.x 11).toNat ≤ run.a.n := by have := related.limit; omega
  have bytes := quote_bytes run s t related.memory related.pointer related.source cursor bound
  have ordinary := classify_zero_ordinary t related.quote related.escape related.lf zero
  have skipped := scalar_skip s 16 (by rw [cursor,limit]; omega) (by
    intro i hi
    rw [bytes i hi]
    exact ordinary i hi)
  have more : t.x 11+16 < t.x 9 := by
    rw [BitVec.lt_def,show (t.x 11+16).toNat = (t.x 11).toNat+16 from
      Lower.add_toNat _ 16 (by have := (t.x 9).isLt; omega)]
    exact inside
  have frame := classify_frame t
  have advanced := classify_advance_more t zero more
  generalize middleEq : execList (ordinaryRun 16) s = middle at *
  generalize classifiedEq : execList classify t = classified at *
  rw [advanced]
  refine ⟨?_,skipped.stack.trans (related.stack.trans frame.2.2.1.symm),?_,?_,?_,?_,?_,?_,?_,?_,?_,?_,?_⟩
  · change CommonMemory run.a middle.mem classified.mem
    rw [skipped.memory,frame.1]
    exact related.memory
  · change t.pc = middle.pc+2916
    rw [skipped.pc,related.pc]
  · intro r absent
    by_cases eleven : r.val = 11
    · have eq : r = 11 := Fin.ext eleven
      subst r
      change middle.x 11 = t.x 11+16
      rw [skipped.cursor,cursor]
      rfl
    · have src : r.val ∉ [0,1,4,11,22] := by simp_all
      have z : r ≠ 0 := by intro eq; have := congrArg Fin.val eq; simp_all
      have e : r ≠ 8 := by intro eq; have : r.val = 8 := congrArg Fin.val eq; simp_all
      change middle.x r = if r.val = 11 then _ else classified.x r
      rw [if_neg eleven,skipped.gp r src,related.gp r absent]
      exact (frame.2.2.2.2.1 r z e).symm
  · intro r high
    change middle.v r = classified.v r
    rw [skipped.vectors,related.vectors r high]
    exact (frame.2.2.2.2.2 r
      (by intro eq; rw [eq] at high; change 6 ≤ 0 at high; omega)
      (by intro eq; rw [eq] at high; change 6 ≤ 4 at high; omega)
      (by intro eq; rw [eq] at high; change 6 ≤ 5 at high; omega)).symm
  · change sourcePointer middle = classified.x 1
    rw [skipped.pointer,related.pointer,frame.2.2.2.2.1 1 (by decide) (by decide)]
  · change classified.x 1 = run.a.source
    rw [frame.2.2.2.2.1 1 (by decide) (by decide),related.source]
  · change (classified.x 9).toNat ≤ run.a.n
    rw [frame.2.2.2.2.1 9 (by decide) (by decide)]
    exact related.limit
  · rw [skipped.gp 6 (by decide)]
    exact related.frame
  · rw [skipped.gp 21 (by decide)]
    exact related.openQuote
  · change classified.v 1 = splat 34
    rw [frame.2.2.2.2.2 1 (by decide) (by decide) (by decide),related.quote]
  · change classified.v 2 = splat 92
    rw [frame.2.2.2.2.2 2 (by decide) (by decide) (by decide),related.escape]
  · change classified.v 3 = splat 10
    rw [frame.2.2.2.2.2 3 (by decide) (by decide) (by decide),related.lf]

#print axioms ScanRelation.more
end SDscan.Split.Quote
