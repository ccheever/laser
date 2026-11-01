import Lz4W.Paths.LWildTransfer
import Lz4W.Paths.LPrologue

/-! [inferred] Wild32 rounds advance physical cursors until the logical end.
The saved ends then discard the speculative suffix before the offset cut.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — literal wild-copy loop.
-/
namespace Lz4W.Paths.L
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 800000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def wildEnd (s : State) : State := execute [81,82] s

theorem wildEnd_eq (s : State) : wildEnd s =
    {s with flags := cmpFlags (s.x 2) (s.x 10),
            pc := if (s.x 2).toNat < (s.x 10).toNat then s.pc+BitVec.ofInt 64 (-16) else s.pc+8} := by
  simp only [wildEnd,execute, Machine.execWords,word_81,word_82,exec_cmp,Lower.exec_branchCond]
  simp [operandSP,operand,shift,State.read,State.readX,State.writeX,Width.bits,BitVec.add_assoc]

theorem wildEnd_segment (c : Context) (s : State)
    (hp : Placed c.base s.mem) (hpc : s.pc = pc c 81) : Segment c s (wildEnd s) 2 := by
  apply follows_segment c [81,82] s hp
  simp [Follows, Machine.WordsSafe, and_assoc,exec_cmp,hpc,AccessSafe,accesses,pc,ptr,BitVec.add_assoc]

theorem literal_wild_round (c : Context) (a : Abstract.State) (original s : State)
    (copied len : Nat) (h : LiteralState c a original s copied)
    (hpc : s.pc = pc c 77) (hx10 : original.x 10 = ptr c.args.dst (a.out.size+len))
    (hin : a.pos+copied+32 ≤ c.args.n) (hout : a.out.size+copied+32 ≤ c.args.cap)
    (hlogical : a.out.size+len ≤ c.args.cap) :
    ∃ t, Segment c s t 6 ∧ LiteralState c a original t (copied+32) ∧
      t.pc = (if copied+32 < len then pc c 77 else pc c 83) := by
  let u := wild32 s
  have hs := wild32_segment c a original s copied h hpc hin hout
  have hu := literalState_wild32 c a original s copied h hpc hin hout
  have upc : u.pc = pc c 81 := by simp [u,hpc,pc,ptr,BitVec.add_assoc]
  have ht := wildEnd_segment c u hu.image upc
  have he := wildEnd_eq u
  have h10 : u.x 10 = ptr c.args.dst (a.out.size+len) := (hu.stable 10 (by decide)).trans hx10
  have hlt : (u.x 2).toNat < (u.x 10).toNat ↔ copied+32 < len := by
    rw [hu.x2,h10]
    have hh := ptr_lt_ptr c.args.dst c.args.cap (a.out.size+(copied+32))
      (a.out.size+len) c.contract.dstNoWrap (by omega) hlogical
    exact hh.trans (by omega)
  refine ⟨wildEnd u,segment_trans c s u _ 4 2 hs ht,?_,?_⟩
  · apply hu.forward ht
    · rw [he]
    · rw [he]
    · rw [he]
    · intro r hr; rw [he]
  · rw [he]
    simp [hlt,upc,pc,ptr,BitVec.add_assoc]

theorem literal_wild_loop (c : Context) (a : Abstract.State) (original s : State)
    (copied len : Nat) (h : LiteralState c a original s copied)
    (hpc : s.pc = pc c 77) (hx10 : original.x 10 = ptr c.args.dst (a.out.size+len))
    (hcopied : copied ≤ len) (hin : a.pos+len+32 ≤ c.args.n)
    (hout : a.out.size+len+32 ≤ c.args.cap) :
    ∃ t k done, len ≤ done ∧ done ≤ len+32 ∧ 0 < k ∧ k ≤ len-copied+6 ∧
      Segment c s t k ∧ LiteralState c a original t done ∧ t.pc = pc c 83 := by
  obtain ⟨u,hs,hu,upc⟩ := literal_wild_round c a original s copied len h hpc hx10
    (by omega) (by omega) (by omega)
  by_cases more : copied+32 < len
  · have upc' : u.pc = pc c 77 := by simpa only [more,↓reduceIte] using upc
    obtain ⟨t,k,done,hd,hdb,hkp,hkb,ht,hi,htpc⟩ := literal_wild_loop c a original u
      (copied+32) len hu upc' hx10 (by omega) hin hout
    exact ⟨t,6+k,done,hd,hdb,by omega,by omega,segment_trans c s u t 6 k hs ht,hi,htpc⟩
  · exact ⟨u,6,copied+32,by omega,by omega,by decide,by omega,hs,hu,
      by simpa only [more,↓reduceIte] using upc⟩
termination_by len-copied
decreasing_by omega

theorem wild_depart_eq (s : State) : execute [83,84,85] s =
    {(s.writeX 0 (s.x 11)).writeX 2 (s.x 10) with pc := s.pc+100} := by
  simp only [execute, Machine.execWords,word_83,word_84,word_85,Lower.exec_logical,Lower.exec_branch]
  simp [execLogical,operand,shift,State.read,State.readX,State.write,State.writeX,Width.bits,
    BitVec.add_assoc]

theorem literal_wild_depart (c : Context) (a : Abstract.State) (original s : State)
    (done len : Nat) (h : LiteralState c a original s done)
    (hpc : s.pc = pc c 83) (hx10 : original.x 10 = ptr c.args.dst (a.out.size+len))
    (hx11 : original.x 11 = ptr c.args.src (a.pos+len)) (hle : len ≤ done) :
    ∃ t, Segment c s t 3 ∧ LiteralState c a original t len ∧ t.pc = pc c 108 := by
  let t := execute [83,84,85] s
  have hs : Segment c s t 3 := by
    apply follows_segment c [83,84,85] s h.image
    simp [Follows, Machine.WordsSafe, and_assoc,Lower.exec_logical,hpc,AccessSafe,accesses,pc,ptr,BitVec.add_assoc]
  have he := wild_depart_eq s
  refine ⟨t,hs,?_,?_⟩
  · refine ⟨frame_trans h.frame hs.frame,?_,?_,?_,?_⟩
    · change LiteralMemory c a (execute _ s).mem len
      rw [he]
      refine ⟨h.memory.history,?_⟩
      intro i hi; exact h.memory.copied i (by omega)
    · change (execute _ s).x 0 = _
      rw [he]
      change s.x 11 = _
      exact (h.stable 11 (by decide)).trans hx11
    · change (execute _ s).x 2 = _
      rw [he]
      change s.x 10 = _
      exact (h.stable 10 (by decide)).trans hx10
    · intro r hr
      change (execute _ s).x r = _
      rw [he]
      have h0 : r.val ≠ 0 := by simp only [List.mem_cons,List.not_mem_nil,or_false] at hr; omega
      have h2 : r.val ≠ 2 := by simp only [List.mem_cons,List.not_mem_nil,or_false] at hr; omega
      have hr0 : r ≠ 0 := by intro he'; exact h0 (congrArg Fin.val he')
      simpa [State.writeX,h0,h2,hr0] using h.stable r hr
  · change (execute _ s).pc = _
    rw [he]
    simp [hpc,pc,ptr,BitVec.add_assoc]

end Lz4W.Paths.L
