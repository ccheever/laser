import Derive.Json.Proofs.Escape
import Derive.Json.Proofs.Needs
import Derive.Proofs.StageFacts

-- @ref LLP 0006.043#33-the-certificate-a-small-object-to-find-finite-obligations-to-check — frozen D1 obligations

namespace Derive.Json.Proofs
open Derive.Proofs Derive Derive.Json Derive.Json.Block Derive.Json.Cert Derive.Bulk
set_option maxRecDepth 4096
set_option maxHeartbeats 3000000

private theorem factors (sim : simulationStatement) (comp : composeStatement)
    (s : State) (xs : List Byte) :
    let after := xs.foldl step s
    let as := stageA.outs s.escaped xs
    let bs := stageB.outs s.inside as
    let cs := stageC.outs s.boundary bs
    after.escaped = xs.foldl stageA.step s.escaped ∧
    after.inside = as.foldl stageB.step s.inside ∧
    after.boundary = bs.foldl stageC.step s.boundary ∧
    (after.failed, after.any) = cs.foldl stageD.step (s.failed, s.any) := by
  have h := sim _ _ _ toStaged step staged.step staging s xs
  change toStaged (xs.foldl step s) =
    xs.foldl (((stageA.compose stageB).compose stageC).compose stageD).step (toStaged s) at h
  rw [(comp _ _ _ _ _ _ _ _ _ _).2] at h
  rw [(comp _ _ _ _ _ (stageA.compose stageB) stageC _ _ _).2] at h
  rw [(comp _ _ _ _ _ stageA stageB _ _ _).2] at h
  rw [(comp _ _ _ _ _ (stageA.compose stageB) stageC _ _ _).1] at h
  rw [(comp _ _ _ _ _ stageA stageB _ _ _).1] at h
  simp only [toStaged, Prod.mk.injEq] at h
  exact ⟨h.1.1.1, h.1.1.2, h.1.2, h.2⟩

private theorem control_out (sim : simulationStatement) (comp : composeStatement)
    (s : State) (xs : List Byte) (i : Nat) (hi : i < xs.length) :
    let cs := stageC.outs s.boundary (stageB.outs s.inside (stageA.outs s.escaped xs))
    cs[i]'(by simpa only [cs, outs_length] using hi) =
      (emit ((xs.take i).foldl step s) xs[i],
        ((xs.take i).foldl step s).inside && isCtrl xs[i]) := by
  dsimp only
  rw [outs_get, outs_get, outs_get]
  simp only [outs_take]
  have f := factors sim comp s (xs.take i)
  rw [← f.2.1, ← f.2.2.1]
  rfl
  all_goals simpa only [outs_length] using hi

private def before (s : State) (blk : Vector Byte 64) (i : Nat) : State :=
  (blk.toList.take i).foldl step s

private def raw (blk : Vector Byte 64) (i : Nat) : Byte := blk.toList.getD i space

private theorem raw_get (blk : Vector Byte 64) (i : Nat) (hi : i < 64) :
    raw blk i = blk[i] := by
  have h : i < blk.toList.length := by simpa using hi
  simp only [raw, List.getD_eq_getElem?_getD, List.getElem?_eq_getElem h,
    Option.getD_some, Vector.getElem_toList]

private theorem pack_raw (pk : packStatement) (f : Byte → Bool) (blk : Vector Byte 64)
    (i : Nat) (hi : i < 64) : (pack f blk).getLsbD i = f (raw blk i) := by
  rw [pk _ _ _ i hi, raw_get blk i hi]

private theorem before_next (s : State) (blk : Vector Byte 64) (i : Nat) (hi : i < 64) :
    before s blk (i + 1) = step (before s blk i) (raw blk i) := by
  have h : i < blk.toList.length := by simpa using hi
  simp only [before, List.take_succ_eq_append_getElem h,
    List.foldl_append, List.foldl_cons, List.foldl_nil, raw_get blk i hi, Vector.getElem_toList]

private theorem after_last (s : State) (blk : Vector Byte 64) :
    blk.toList.foldl step s = step (before s blk 63) (raw blk 63) := by
  have h := before_next s blk 63 (by omega)
  have ht : blk.toList.take 64 = blk.toList := List.take_of_length_le (by simp)
  simpa only [before, ht] using h

private theorem escape_lanes (sim : simulationStatement) (comp : composeStatement)
    (ps : packedScanStatement) (pk : packStatement) (o4 : O4_escape)
    (c : Carry) (s : State) (blk : Vector Byte 64) (hr : rel c s)
    (i : Nat) (hi : i < 64) :
    (escapes (pack (· == backslash) blk) c.escape).1.getLsbD i = (before s blk i).escaped := by
  have hs := (o4 (pack (· == backslash) blk) c.escape).1
  have hs' : PackedScan 64 stageA.step (raw blk) s.escaped
      (escapes (pack (· == backslash) blk) c.escape).1 := by
    constructor
    · intro _; rw [hs.1 (by omega), hr.1]
    · intro j hj
      rw [hs.2 j hj]
      dsimp only
      rw [pack_raw pk _ blk j (by omega)]
      rfl
  have hp := packed_fold ps stageA.step blk.toList space s.escaped _ (by simp) hs' i hi
  exact hp.trans (factors sim comp s (blk.toList.take i)).1.symm

private theorem quote_lanes (sim : simulationStatement) (comp : composeStatement)
    (ps : packedScanStatement) (pk : packStatement) (o4 : O4_escape)
    (c : Carry) (s : State) (blk : Vector Byte 64) (hr : rel c s)
    (i : Nat) (hi : i < 64) :
    (masks c blk).Q.getLsbD i = unq (raw blk i) (before s blk i).escaped := by
  simp only [masks, BitVec.getLsbD_and, BitVec.getLsbD_not,
    pack_raw pk _ blk i hi, escape_lanes sim comp ps pk o4 c s blk hr i hi,
    hi, decide_true, Bool.true_and, unq]

private theorem inside_lanes (sim : simulationStatement) (comp : composeStatement)
    (ps : packedScanStatement) (pk : packStatement) (o4 : O4_escape) (o5 : O5_prefixXor)
    (c : Carry) (s : State) (blk : Vector Byte 64) (hr : rel c s)
    (i : Nat) (hi : i < 64) :
    ((masks c blk).I ^^^ (masks c blk).Q).getLsbD i = (before s blk i).inside := by
  let as := stageA.outs s.escaped blk.toList
  let q := (masks c blk).Q
  have qas (j : Nat) (hj : j < 64) : q.getLsbD j = (as.getD j (space, false)).2 := by
    rw [quote_lanes sim comp ps pk o4 c s blk hr j hj]
    have hj' : j < as.length := by simp [as, outs_length, hj]
    rw [List.getD_eq_getElem?_getD, List.getElem?_eq_getElem hj']
    simp only [Option.getD_some, as]
    rw [outs_get stageA s.escaped blk.toList j (by simpa using hj)]
    rw [← (factors sim comp s (blk.toList.take j)).1]
    rw [raw_get blk j hj]
    rfl
  have hs := (o5 q c.inside).1
  have hs' : PackedScan 64 stageB.step (fun j => as.getD j (space, false)) s.inside
      (prefixXor q ^^^ fill c.inside ^^^ q) := by
    constructor
    · intro _; rw [hs.1 (by omega), hr.2.1]
    · intro j hj
      rw [hs.2 j hj]
      dsimp only
      rw [qas j (by omega)]
      rfl
  have h := packed_fold ps stageB.step as (space, false) s.inside _
    (by simp [as, outs_length]) hs' i hi
  rw [show as.take i = stageA.outs s.escaped (blk.toList.take i) by exact outs_take _ _ _ _] at h
  exact h.trans (factors sim comp s (blk.toList.take i)).2.1.symm

private theorem scalar_lanes (sim : simulationStatement) (comp : composeStatement)
    (ps : packedScanStatement) (pk : packStatement) (o4 : O4_escape) (o7 : O7_lane)
    (c : Carry) (s : State) (blk : Vector Byte 64) (hr : rel c s)
    (i : Nat) (hi : i < 64) :
    (masks c blk).N.getLsbD i = !(step (before s blk i) (raw blk i)).boundary := by
  change (~~~(pack isOp blk ||| pack isWs blk) &&& ~~~(masks c blk).Q).getLsbD i = _
  simp only [BitVec.getLsbD_and, BitVec.getLsbD_or, BitVec.getLsbD_not,
    pack_raw pk _ blk i hi, quote_lanes sim comp ps pk o4 c s blk hr i hi,
    hi, decide_true, Bool.true_and]
  exact (o7 (raw blk i) (before s blk i).escaped false false false).2.2

private theorem follows_lanes (sim : simulationStatement) (comp : composeStatement)
    (ps : packedScanStatement) (pk : packStatement) (o4 : O4_escape)
    (o6 : O6_predecessor) (o7 : O7_lane)
    (c : Carry) (s : State) (blk : Vector Byte 64) (hr : rel c s)
    (i : Nat) (hi : i < 64) (hout : (before s blk i).inside = false) :
    (((masks c blk).N <<< 1) ||| (if c.scalar then 1 else 0)).getLsbD i =
      !(before s blk i).boundary := by
  have hs := o6 (masks c blk).N c.scalar
  cases i with
  | zero =>
    rw [hs.1 (by omega)]
    exact hr.2.2 hout
  | succ j =>
    rw [hs.2 j hi]
    dsimp only
    rw [scalar_lanes sim comp ps pk o4 o7 c s blk hr j (by omega),
      ← before_next s blk j (by omega)]

private theorem carry_out (sim : simulationStatement) (comp : composeStatement)
    (ps : packedScanStatement) (pk : packStatement) (o4 : O4_escape)
    (o5 : O5_prefixXor) (o7 : O7_lane)
    (c : Carry) (s : State) (blk : Vector Byte 64) (hr : rel c s) :
    rel (blockStep c blk (validMask 64)).1 (blk.toList.foldl step s) := by
  refine ⟨?_, ?_, ?_⟩
  · have h := (o4 (pack (· == backslash) blk) c.escape).2
    rw [pack_raw pk _ blk 63 (by omega),
      escape_lanes sim comp ps pk o4 c s blk hr 63 (by omega)] at h
    exact h.trans (by rw [after_last]; rfl)
  · have h := (o5 (masks c blk).Q c.inside).2
    change (masks c blk).I.getLsbD 63 =
      (((masks c blk).I ^^^ (masks c blk).Q).getLsbD 63 != (masks c blk).Q.getLsbD 63) at h
    rw [inside_lanes sim comp ps pk o4 o5 c s blk hr 63 (by omega),
      quote_lanes sim comp ps pk o4 c s blk hr 63 (by omega)] at h
    exact h.trans (by rw [after_last]; rfl)
  · intro _
    exact (scalar_lanes sim comp ps pk o4 o7 c s blk hr 63 (by omega)).trans
      (by rw [after_last])

private theorem index_lanes (sim : simulationStatement) (comp : composeStatement)
    (ps : packedScanStatement) (pk : packStatement) (vm : validMaskStatement)
    (o4 : O4_escape) (o5 : O5_prefixXor) (o6 : O6_predecessor) (o7 : O7_lane)
    (c : Carry) (s : State) (blk : Vector Byte 64) (hr : rel c s)
    (r i : Nat) (hi : i < 64) :
    (blockStep c blk (validMask r)).2.1.getLsbD i =
      (decide (i < r) && emit (before s blk i) (raw blk i)) := by
  let m := masks c blk
  let follows := (m.N <<< 1) ||| (if c.scalar then 1 else 0)
  change (((m.O ||| (~~~(m.O ||| m.W) &&& ~~~follows)) &&& ~~~(m.I ^^^ m.Q)) &&&
    validMask r).getLsbD i = _
  have hinside : (m.I ^^^ m.Q).getLsbD i = (before s blk i).inside :=
    inside_lanes sim comp ps pk o4 o5 c s blk hr i hi
  simp only [BitVec.getLsbD_and, BitVec.getLsbD_or, BitVec.getLsbD_not,
    vm r i hi, hi, decide_true, Bool.true_and,
    hinside]
  have ho : m.O.getLsbD i = isOp (raw blk i) := pack_raw pk isOp blk i hi
  have hw : m.W.getLsbD i = isWs (raw blk i) := pack_raw pk isWs blk i hi
  rw [ho, hw]
  by_cases hout : (before s blk i).inside = false
  · rw [follows_lanes sim comp ps pk o4 o6 o7 c s blk hr i hi hout]
    have h := (o7 (raw blk i) (before s blk i).escaped (before s blk i).inside
      (!(before s blk i).boundary) (decide (i < r))).1
    have hcancel : ∀ a b : Bool, ((a != b) != b) = a := by decide
    simpa only [Bool.not_not, hcancel, emit] using h
  · have hin : (before s blk i).inside = true := by cases h : (before s blk i).inside <;> simp_all
    simp [emit, hin]

private theorem inclusive_lanes (sim : simulationStatement) (comp : composeStatement)
    (ps : packedScanStatement) (pk : packStatement) (o4 : O4_escape) (o5 : O5_prefixXor)
    (c : Carry) (s : State) (blk : Vector Byte 64) (hr : rel c s)
    (i : Nat) (hi : i < 64) :
    (masks c blk).I.getLsbD i =
      ((before s blk i).inside != unq (raw blk i) (before s blk i).escaped) := by
  have h := inside_lanes sim comp ps pk o4 o5 c s blk hr i hi
  rw [BitVec.getLsbD_xor, quote_lanes sim comp ps pk o4 c s blk hr i hi] at h
  rw [← h]
  exact ((show ∀ a b : Bool, ((a ^^ b) != b) = a by decide) _ _).symm

private theorem failure_bit (sim : simulationStatement) (comp : composeStatement)
    (ps : packedScanStatement) (pk : packStatement) (o4 : O4_escape) (o5 : O5_prefixXor)
    (o7 : O7_lane) (c : Carry) (s : State) (blk : Vector Byte 64) (hr : rel c s)
    (i : Nat) (hi : i < 64) :
    ((masks c blk).ctrl &&& (masks c blk).I).getLsbD i =
      ((stageC.outs s.boundary (stageB.outs s.inside (stageA.outs s.escaped blk.toList)))[i]'(by simpa only [outs_length, Vector.length_toList] using hi)).2 := by
  rw [control_out sim comp s blk.toList i (by simpa using hi)]
  simp only [BitVec.getLsbD_and, inclusive_lanes sim comp ps pk o4 o5 c s blk hr i hi,
    show (masks c blk).ctrl.getLsbD i = isCtrl (raw blk i) from pack_raw pk isCtrl blk i hi]
  rw [raw_get blk i hi]
  exact (o7 blk[i] (before s blk i).escaped (before s blk i).inside false false).2.1

private theorem failure_out (sim : simulationStatement) (comp : composeStatement)
    (ps : packedScanStatement) (pk : packStatement) (por : packedOrStatement)
    (o4 : O4_escape) (o5 : O5_prefixXor) (o7 : O7_lane)
    (c : Carry) (s : State) (blk : Vector Byte 64) (hr : rel c s) (hf : s.failed = false)
    (valid : Mask) : (blockStep c blk valid).2.2 = (blk.toList.foldl step s).failed := by
  let cs := stageC.outs s.boundary (stageB.outs s.inside (stageA.outs s.escaped blk.toList))
  let m := (masks c blk).ctrl &&& (masks c blk).I
  have hreduce := por (Bool × Bool) cs Prod.snd s.failed m (by simp [cs, outs_length])
    (fun i hi => failure_bit sim comp ps pk o4 o5 o7 c s blk hr i hi)
  have hsim := sim (Bool × Bool) Bool (Bool × Bool) Prod.fst stageD.step
    (fun b x => b || x.2) (by intro s a; rfl) (s.failed, s.any) cs
  have hfactor := congrArg Prod.fst (factors sim comp s blk.toList).2.2.2
  change (blk.toList.foldl step s).failed = _ at hfactor
  change (m != 0) = _
  rw [hfactor, hsim, hreduce, hf]
  rfl

theorem block_general_of_library (sim : simulationStatement) (comp : composeStatement)
    (ps : packedScanStatement) (pk : packStatement) (vm : validMaskStatement)
    (por : packedOrStatement) (o4 : O4_escape) :
    BlockRefines serial State.failed rel space blockStep := by
  intro c s blk r _ _ hr hf _
  refine ⟨failure_out sim comp ps pk por o4 prefixXor_scan lanes c s blk hr hf _, ?_, ?_⟩
  · intro _
    exact carry_out sim comp ps pk o4 prefixXor_scan lanes c s blk hr
  · intro i hi
    exact index_lanes sim comp ps pk vm o4 prefixXor_scan predecessor lanes c s blk hr r i hi

private theorem fast_inside_masks (c : Carry) (blk : Vector Byte 64)
    (hq : (masks c blk).Q = 0) (hc : c.inside = true) :
    (masks c blk).I = BitVec.allOnes 64 := by
  change prefixXor (masks c blk).Q ^^^ fill c.inside = _
  rw [hq, hc]
  decide

private theorem fast_index_zero (c : Carry) (blk : Vector Byte 64) (valid : Mask)
    (hq : (masks c blk).Q = 0) (hc : c.inside = true) :
    (blockStep c blk valid).2.1 = 0 := by
  change (_ &&& ~~~((masks c blk).I ^^^ (masks c blk).Q)) &&& valid = _
  rw [hq, fast_inside_masks c blk hq hc]
  simp

theorem block_fast_of_general (general : BlockRefines serial State.failed rel space blockStep) :
    BlockRefines serial State.failed rel space blockStepFast := by
  intro c s blk r hr0 hr64 hr hf hp
  have hg := general c s blk r hr0 hr64 hr hf hp
  dsimp only at hg ⊢
  by_cases hfast : ((masks c blk).Q == 0 && c.inside) = true
  · have hh : ((masks c blk).Q == 0) = true ∧ c.inside = true := by simpa only [Bool.and_eq_true] using hfast
    have hq : (masks c blk).Q = 0 := by simpa using hh.1
    have hc : c.inside = true := hh.2
    have hI := fast_inside_masks c blk hq hc
    have hfl : (blockStep c blk (validMask r)).2.2 = ((masks c blk).ctrl != 0) := by
      change (((masks c blk).ctrl &&& (masks c blk).I) != 0) = _
      rw [hI, BitVec.and_allOnes]
    have hz := fast_index_zero c blk (validMask r) hq hc
    simp only [blockStepFast, hfast, ↓reduceIte]
    refine ⟨hfl.symm.trans hg.1, ?_, ?_⟩
    · intro hclean
      have hrel := hg.2.1 hclean
      have hin : (blk.toList.foldl serial.step s).inside = true := by
        rw [← hrel.2.1]
        change (masks c blk).I.getLsbD 63 = true
        rw [hI]
        decide
      refine ⟨hrel.1, ?_, ?_⟩
      · change c.inside = _
        rw [hc, hin]
      · intro hout
        change (blk.toList.foldl serial.step s).inside = false at hout
        rw [hin] at hout
        contradiction
    · intro i hi
      have h := hg.2.2 i hi
      rw [hz] at h
      exact h
  · have hfalse : ((masks c blk).Q == 0 && c.inside) = false := by
      cases h : ((masks c blk).Q == 0 && c.inside) <;> simp_all
    simpa only [blockStepFast, hfalse, Bool.false_eq_true, ↓reduceIte] using hg

theorem block_of_library (sim : simulationStatement) (comp : composeStatement)
    (ps : packedScanStatement) (pk : packStatement) (vm : validMaskStatement)
    (por : packedOrStatement) : O9_block := by
  have hg := block_general_of_library sim comp ps pk vm por escape_scan
  exact ⟨hg, block_fast_of_general hg⟩

end Derive.Json.Proofs
