import Validator.Showcase.Utf8ProofAscii
import Validator.Showcase.Utf8ProofTail

/-!
[inferred] One 64-byte iteration. The invariant retains the stale vector
literally, its matching incompleteness carry, and history only on zero error.
-- @ref LLP 0002.003#113-s1-the-crux — block-step obligations.
-/
namespace Validator.Showcase.Utf8Program
open FragmentExt Validator.Utf8

set_option maxRecDepth 10000
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

def Good (s : State) : Prop :=
  s.v inc = Lookup.incomplete (s.v prev) ∧ (Lookup.allZero (s.v err) = true → Safe (s.v prev))

def Accept (s : State) (bs : List Byte) : Bool :=
  Lookup.allZero (s.v err) && scanByte (lane (s.v prev) 13) (lane (s.v prev) 14) (lane (s.v prev) 15) bs

def probe : FragmentExt.Stmt := FragmentExt.block [loads,
  i (.vbin .or 4 0 1), i (.vbin .or 5 2 3), i (.vbin .or 4 4 5),
  .inst (.umax 4 4), .inst (.fmov32 2 4)]

def rawBlock (m : Mem) (p : Addr) : List Byte :=
  fourBytes (m.readLE p 16) (m.readLE (p+16) 16) (m.readLE (p+32) 16) (m.readLE (p+48) 16)

theorem rawBlock_eq (m : Mem) (p : Addr) : rawBlock m p = Utf8Layer.bytes m p 64 := by
  have h16 := Utf8Layer.bytes_add m p 16 16
  have h32 := Utf8Layer.bytes_add m p 32 16
  have h48 := Utf8Layer.bytes_add m p 48 16
  simpa [rawBlock,fourBytes,Utf8Layer.load_bytes,← h16,← h32] using h48.symm

theorem four_safe (e p a b c d : V128) (hs : Safe p)
    (hz : Lookup.allZero (fourErrors e p a b c d) = true) : Safe d := by
  simp only [fourErrors,Utf8Layer.zero_or,Bool.and_eq_true] at hz
  exact safe_errors c d (safe_errors b c (safe_errors a b
    (safe_errors p a hs hz.1.1.1.2) hz.1.1.2) hz.1.2) hz.2

theorem probe_correct (f : Nat) (s : State) (hr : Ready s) : ∃ t,
    FragmentExt.exec f probe s = some t ∧ t.x 0 = s.x 0 ∧ t.x 1 = s.x 1 ∧ t.x 3 = s.x 3 ∧
    t.mem = s.mem ∧ Ready t ∧ t.v prev = s.v prev ∧ t.v err = s.v err ∧ t.v inc = s.v inc ∧
    fourBytes (t.v 0) (t.v 1) (t.v 2) (t.v 3) = rawBlock s.mem (s.x 0) ∧
    t.x 2 = (FragmentExt.umax ((t.v 0 ||| t.v 1) ||| (t.v 2 ||| t.v 3))).setWidth 64 := by
  obtain ⟨u,hu,hux,hum,hur,hu0,hu1,hu2,hu3,hup,hue,hui⟩ := loads_correct f s hr
  dsimp [prev,err,inc] at hup hue hui
  let t := (FragmentExt.exec f (FragmentExt.block [i (.vbin .or 4 0 1),
    i (.vbin .or 5 2 3),i (.vbin .or 4 4 5),.inst (.umax 4 4),.inst (.fmov32 2 4)]) u).getD u
  have ht : FragmentExt.exec f probe s = some t := by
    simp [probe,FragmentExt.block,FragmentExt.exec,hu,t,i]
  refine ⟨t,ht,?_,?_,?_,?_,?_,?_,?_,?_,?_,?_⟩
  all_goals simp [t,FragmentExt.block,FragmentExt.exec,i,FragmentExt.Instr.eval,
    Showcase.Instr.eval,VecOp.eval,State.setV,State.setX,
    Ready,h1,l1,h2,nibble,e0,f0,highBit,maxBytes,prev,err,inc,Utf8Layer.fmov_byte,
    rawBlock,hux,hum,hu0,hu1,hu2,hu3,hup,hue,hui] at hur ⊢
  exact hur

theorem probe_ascii (s : State) (h : (s.x 2).getLsbD 7 = false)
    (hx : s.x 2 = (FragmentExt.umax ((s.v 0 ||| s.v 1) ||| (s.v 2 ||| s.v 3))).setWidth 64) :
    ∀ b ∈ fourBytes (s.v 0) (s.v 1) (s.v 2) (s.v 3), b ≤ 127 := by
  rw [hx] at h
  have hh : ∀ j, j < 16 → lane ((s.v 0 ||| s.v 1) ||| (s.v 2 ||| s.v 3)) j ≤ 127 := by
    apply (Utf8Layer.umax_ascii _).mp
    simpa using h
  intro b hb
  simp only [fourBytes,List.mem_append,Layer.bytes,List.mem_map,List.mem_range] at hb
  rcases hb with ((⟨j,hj,rfl⟩ | ⟨j,hj,rfl⟩) | ⟨j,hj,rfl⟩) | ⟨j,hj,rfl⟩
  all_goals have hjj := hh j hj
  all_goals simp only [lane_or,Utf8Layer.or_ascii] at hjj
  · exact hjj.1.1
  · exact hjj.1.2
  · exact hjj.2.1
  · exact hjj.2.2

theorem ascii_correct (f : Nat) (s : State) (hr : Ready s) (hg : Good s)
    (ha : ∀ b ∈ fourBytes (s.v 0) (s.v 1) (s.v 2) (s.v 3), b ≤ 127) : ∃ t,
    FragmentExt.exec f ascii s = some t ∧ t.x 0 = s.x 0+64 ∧ t.x 1 = s.x 1 ∧ t.x 3 = s.x 3 ∧
    t.mem = s.mem ∧ Ready t ∧ Good t ∧
    (∀ bs, Accept t bs = Accept s (fourBytes (s.v 0) (s.v 1) (s.v 2) (s.v 3) ++ bs)) := by
  let t := (s.setV err (s.v err ||| s.v inc)).setX 0 (s.x 0+64)
  have ht : FragmentExt.exec f ascii s = some t := by
    simp [ascii,advance,imm,FragmentExt.block,FragmentExt.exec,i,FragmentExt.Instr.eval,
      Showcase.Instr.eval,Arg.eval,VecOp.eval,IntOp.eval,State.setV,t]
  refine ⟨t,ht,rfl,?_,?_,rfl,?_,?_,?_⟩
  · simp [t,State.setX,State.setV]
  · simp [t,State.setX,State.setV]
  · simpa [t,Ready,State.setX,State.setV,err,h1,l1,h2,nibble,e0,f0,highBit,maxBytes] using hr
  · rcases hg with ⟨hi,hs⟩
    simp only [Good,t,State.setX,State.setV,show prev ≠ err from by decide,show inc ≠ err from by decide,↓reduceIte]
    refine ⟨hi,?_⟩
    intro hz
    rw [Utf8Layer.zero_or] at hz
    exact hs (Bool.and_eq_true_iff.mp hz).1
  · intro bs
    simp only [Accept,t,State.setX,State.setV,show prev ≠ err from by decide,↓reduceIte,Utf8Layer.zero_or]
    cases he : Lookup.allZero (s.v err) with
    | false => simp
    | true =>
      simp only [Bool.true_and]
      rw [ascii_stale (s.v prev) _ bs (hg.2 he) (by simp [fourBytes]) ha,← hg.1]

theorem nonascii_correct (f : Nat) (s : State) (hr : Ready s) (hg : Good s) : ∃ t,
    FragmentExt.exec f nonascii s = some t ∧ t.x 0 = s.x 0+64 ∧ t.x 1 = s.x 1 ∧ t.x 3 = s.x 3 ∧
    t.mem = s.mem ∧ Ready t ∧ Good t ∧
    (∀ bs, Accept t bs = Accept s (fourBytes (s.v 0) (s.v 1) (s.v 2) (s.v 3) ++ bs)) := by
  obtain ⟨u,hu,hux,hum,hur,hue,hup⟩ := checkFour_correct f s hr
  have h3 := hup 3 (Or.inl (by decide))
  let t := ((u.setV inc (Lookup.incomplete (s.v 3))).setV prev (s.v 3)).setX 0 (s.x 0+64)
  have ht : FragmentExt.exec f nonascii s = some t := by
    simp [nonascii,advance,imm,FragmentExt.block,FragmentExt.exec,hu,i,FragmentExt.Instr.eval,
      Showcase.Instr.eval,Arg.eval,VecOp.eval,IntOp.eval,State.setV,h3,hur.2.2.2.2.2.2.2,
      Lookup.incomplete,← max_eq,BitVec.or_self,hux,t]
    rfl
  refine ⟨t,ht,rfl,?_,?_,hum,?_,?_,?_⟩
  · simp [t,State.setX,State.setV,hux]
  · simp [t,State.setX,State.setV,hux]
  · simpa [t,Ready,State.setX,State.setV,prev,inc,h1,l1,h2,nibble,e0,f0,highBit,maxBytes] using hur
  · simp only [Good,t,State.setX,State.setV,show inc ≠ prev from by decide,show err ≠ prev from by decide,
      show err ≠ inc from by decide,↓reduceIte]
    refine ⟨True.intro,?_⟩
    intro hz
    rw [hue] at hz
    have hz' := hz
    simp only [fourErrors,Utf8Layer.zero_or,Bool.and_eq_true] at hz'
    exact four_safe _ _ _ _ _ _ (hg.2 hz'.1.1.1.1) hz
  · intro bs
    simp only [Accept,t,State.setX,State.setV,show err ≠ prev from by decide,
      show err ≠ inc from by decide,↓reduceIte,hue]
    exact four_scan _ _ _ _ _ _ bs

theorem loopBody_correct (f : Nat) (s : State) (hr : Ready s) (hg : Good s) : ∃ t,
    FragmentExt.exec f loopBody s = some t ∧ t.x 0 = s.x 0+64 ∧ t.x 1 = s.x 1 ∧ t.x 3 = s.x 3 ∧
    t.mem = s.mem ∧ Ready t ∧ Good t ∧
    (∀ bs, Accept t bs = Accept s (Utf8Layer.bytes s.mem (s.x 0) 64 ++ bs)) := by
  obtain ⟨u,hu,hu0,hu1,hu3,hum,hur,hup,hue,hui,hub,huf⟩ := probe_correct f s hr
  have hug : Good u := by simpa only [Good,hup,hue,hui] using hg
  cases hb : (u.x 2).getLsbD 7 with
  | false =>
    obtain ⟨t,ht,ht0,ht1,ht3,htm,htr,htg,hta⟩ := ascii_correct f u hur hug (probe_ascii u hb huf)
    refine ⟨t,?_,ht0.trans (congrArg (·+64) hu0),ht1.trans hu1,ht3.trans hu3,
      htm.trans hum,htr,htg,?_⟩
    · change FragmentExt.exec f (.seq probe (.bitIf 2 7 nonascii ascii)) s = some t
      rw [FragmentExt.exec,hu]
      rw [Option.bind_some,FragmentExt.exec]
      change (if (u.x 2).getLsbD 7 then FragmentExt.exec f nonascii u else FragmentExt.exec f ascii u) = some t
      rw [hb]
      exact ht
    · intro bs; rw [hta,hub,rawBlock_eq]
      simp only [Accept,hup,hue]
  | true =>
    obtain ⟨t,ht,ht0,ht1,ht3,htm,htr,htg,hta⟩ := nonascii_correct f u hur hug
    refine ⟨t,?_,ht0.trans (congrArg (·+64) hu0),ht1.trans hu1,ht3.trans hu3,
      htm.trans hum,htr,htg,?_⟩
    · change FragmentExt.exec f (.seq probe (.bitIf 2 7 nonascii ascii)) s = some t
      rw [FragmentExt.exec,hu]
      rw [Option.bind_some,FragmentExt.exec]
      change (if (u.x 2).getLsbD 7 then FragmentExt.exec f nonascii u else FragmentExt.exec f ascii u) = some t
      rw [hb]
      exact ht
    · intro bs; rw [hta,hub,rawBlock_eq]
      simp only [Accept,hup,hue]

end Validator.Showcase.Utf8Program
