import Layout.Dscan.SliceL.Facts

/-! [inferred] Lift the existing control laws to the frozen complete-state
relation and its exact target instruction segments.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain safety and fetch evidence on every emitted instruction.
-/
namespace Layout.Dscan.SliceL
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem exec_branch (link : Bool) (off : Addr) (s : MState) :
    Word.exec (.branch link off) s = {s with machine := exec (.branch link off) s.machine} := by
  simp [Word.exec, written, Conformance.stores]

theorem exec_ret (s : MState) :
    Word.exec (.branchReg 30 true) s = {s with machine := exec (.branchReg 30 true) s.machine} := by
  simp [Word.exec, written, Conformance.stores]

theorem segment_branch {c : Candidate} (e : Entry c) (h : check c = true)
    (s : MState) (entry : s.entry = e.initial.entry) (word : Nat)
    (small : word < c.map.newCodeWords) (atPC : s.machine.pc = e.a.imageBase+BitVec.ofNat 64 (4*word))
    (link : Bool) (off : Addr)
    (decoded : decode (s.machine.mem.readLE s.machine.pc 4) = some (.branch link off)) :
    Segment c [.branch link off] s := by
  refine ⟨⟨decoded, trivial⟩, ?_, ⟨?_, trivial⟩, ?_⟩
  · simp [Word.Safe, Lower.accesses]
  · change CodePC c.artifact.words c.artifact.codeBitmap s.entry.input.imageBase s.machine.pc
    rw [entry, e.artifact.canonical]
    change CodePC c.artifact.words c.artifact.codeBitmap e.a.imageBase s.machine.pc
    rw [atPC]
    exact new_codePC e h word small
  · intro i member
    have eq : i = .branch link off := by simpa using member
    subst i
    intro t
    cases link <;> exact ⟨rfl,rfl,rfl,rfl,by intros; rfl⟩

theorem segment_ret {c : Candidate} (e : Entry c) (h : check c = true)
    (s : MState) (entry : s.entry = e.initial.entry) (word : Nat)
    (small : word < c.map.newCodeWords) (atPC : s.machine.pc = e.a.imageBase+BitVec.ofNat 64 (4*word))
    (decoded : decode (s.machine.mem.readLE s.machine.pc 4) = some (.branchReg 30 true)) :
    Segment c [.branchReg 30 true] s := by
  refine ⟨⟨decoded, trivial⟩, ?_, ⟨?_, trivial⟩, ?_⟩
  · simp [Word.Safe, Lower.accesses]
  · change CodePC c.artifact.words c.artifact.codeBitmap s.entry.input.imageBase s.machine.pc
    rw [entry, e.artifact.canonical]
    change CodePC c.artifact.words c.artifact.codeBitmap e.a.imageBase s.machine.pc
    rw [atPC]
    exact new_codePC e h word small
  · intro i member
    have eq : i = .branchReg 30 true := by simpa using member
    subst i
    intro t
    exact ⟨rfl,rfl,rfl,rfl,by intros; rfl⟩

theorem segment_append {c : Candidate} {left right : List Instr} {s : MState}
    (a : Segment c left s) (b : Segment c right (Word.execute left s)) :
    Segment c (left++right) s :=
  ⟨(Word.decodes_append ..).mpr ⟨a.decoded,b.decoded⟩,
   (Word.safe_append ..).mpr ⟨a.safe,b.safe⟩,
   (Word.inCode_append ..).mpr ⟨a.inCode,b.inCode⟩,
   fun i h => (List.mem_append.mp h).elim (a.reserved i) (b.reserved i)⟩

theorem reached_next {c : Candidate} {e : Entry c} {p : Pairing e}
    {run : OldExecution p} {typing : Typing run} {k : Nat} {s t s' : MState}
    (rel : Related run typing k s t) (step : FragmentV1Machine.step s = some s') :
    FragmentV1Machine.run (k+1) p.initial = some s' := by
  exact Word.run_trans rel.reached (by simp [FragmentV1Machine.run, step])

theorem old_boundary {c : Candidate} {e : Entry c} {p : Pairing e}
    (run : OldExecution p) (k : Nat) (within : k ≤ run.fuel) (s : MState)
    (reached : FragmentV1Machine.run k p.initial = some s) :
    (k < run.fuel → InsideImage oldImage.words p.a.imageBase s.machine.pc) ∧
    (k = run.fuel → s.machine.pc = p.initial.machine.x 30 ∧
      ¬ InsideImage oldImage.words p.a.imageBase s.machine.pc) := by
  have raw : Arm64.run k p.initial.machine = some s.machine := by
    rw [← FragmentV1Machine.run_projection, reached]
    rfl
  have boundary := run.external k within s.machine raw
  rw [p.artifact.canonical] at boundary
  exact ⟨boundary.1, fun eq => ⟨(boundary.2 eq).1, (boundary.2 eq).2.2⟩⟩

theorem finish {c : Candidate} {e : Entry c} {p : Pairing e}
    {run : OldExecution p} {typing : Typing run} {k : Nat} {s t s' t' : MState}
    (before : k < run.fuel) (rel : Related run typing k s t)
    (step : FragmentV1Machine.step s = some s')
    (oldMem : s'.machine.mem = s.machine.mem) (newMem : t'.machine.mem = t.machine.mem)
    (oldInit : s'.initialized = s.initialized) (newInit : t'.initialized = t.initialized)
    (newEntry : t'.entry = t.entry)
    (state : AddressUse.Related p.resume p.policy.oldPool p.policy.newPool
      (p.policy.LiveRel p.resume s'.initialized) (typing.env (k+1)) s'.machine t'.machine)
    (pc : k+1 < run.fuel → CodeRel c.map p.a.imageBase e.a.imageBase s'.machine.pc t'.machine.pc)
    (returned : k+1 = run.fuel → t'.machine.pc = e.initial.machine.x 30) :
    Related run typing (k+1) s' t' := by
  have reached := reached_next rel step
  refine ⟨by omega, reached, Word.run_entry reached,
    newEntry.trans rel.newEntry, state, ?_, ?_, ?_, ?_, pc, returned⟩
  · intro address fixed
    rw [oldInit, newInit]
    exact rel.ghosts address fixed
  · intro j bound
    rw [oldInit, newInit]
    exact rel.poolGhosts j bound
  · rw [oldMem]
    exact rel.oldPlaced
  · rw [newMem]
    exact rel.newPlaced

end Layout.Dscan.SliceL
