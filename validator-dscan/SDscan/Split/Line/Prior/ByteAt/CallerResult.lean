import SDscan.Split.Line.Prior.ByteAt.Arguments

/-! [inferred] Before the first unbridged scanner, an actual accepted byte-at
result gives the logical pre-EOF cursor bound with no descriptor or numeric
premise. The actual scalar-prefix monitor and safe loads supply its arguments.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — discharge callee entry assumptions from the real prefix.
-/
namespace SDscan.Split.Line.Prior.ByteAt
open Validator Arm64 Showcase ScanSpec Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem canonical_arguments (run : Run 3) (trace : SourceTrace run) (remaining : List Arm64.Instr)
    (state : FragmentV1Machine.State) (history : History run trace remaining state)
    (path : Path run history.headCode (Reference.state 3 run.a run.target))
    (sourceInit : state.initialized (run.a.frames+2272) = true)
    (capacityInit : state.initialized (run.a.frames+2280) = true) :
    atSource state.machine = run.a.source ∧ atCapacity state.machine = BitVec.ofNat 64 (run.a.n+64) := by
  obtain ⟨old,input,_entry,homes⟩ := source_homes_at_prefix run trace remaining state history path
  have members : (2272,1) ∈ ScalarTyping.Typing.proposal.slots ∧
      (2280,3) ∈ ScalarTyping.Typing.proposal.slots := by decide +kernel
  have first := homes (2272,1) members.1 (by change state.initialized (old.a.frames+2272) = true; rw [input]; exact sourceInit)
  have second := homes (2280,3) members.2 (by change state.initialized (old.a.frames+2280) = true; rw [input]; exact capacityInit)
  change state.machine.mem.readLE (old.a.frames+2272) 8 = old.a.source at first
  change state.machine.mem.readLE (old.a.frames+2280) 8 = BitVec.ofNat 64 (old.a.n+64) at second
  rw [input] at first second
  unfold atSource atCapacity
  rw [history.facts.base]
  exact ⟨first,second⟩

theorem caller_accepted_bound (run : Run 3) (trace : SourceTrace run) (remaining : List Arm64.Instr)
    (state : FragmentV1Machine.State) (history : History run trace remaining state)
    (path : Path run history.headCode (Reference.state 3 run.a run.target))
    (pc : state.machine.pc = run.a.imageBase+5068)
    (accept : Byte → Bool) (zeroRejected : accept 0 = false) (lfRejected : accept 10 = false)
    (accepted : accept (((Word.execute (atPath (atInside state.machine)) state).machine.x 0).setWidth 8) = true) :
    (atIndex state.machine).toNat < run.a.n := by
  obtain ⟨_rest,_split,safe,_decoded,_inCode,_returned⟩ := actual_matched_return run trace remaining state history pc
  have nowrap : (state.machine.x 6).toNat+25904 ≤ 2^64 := by
    rw [history.facts.base]; exact run.entry.frameNoWrap
  by_cases inside : (atIndex state.machine).toNat < (atCapacity state.machine).toNat
  · have parts := safe
    rw [atPath,Word.safe_append,Word.safe_append] at parts
    have boolean : atInside state.machine = true := by
      simpa only [atInside,decide_eq_true_eq] using inside
    have middle : Word.Safe atRead (Word.execute atHead state) := by simpa only [boolean,↓reduceIte] using parts.1.2
    have values := canonical_arguments run trace remaining state history path
      (source_initialized run state history.facts.base middle)
      (capacity_initialized run state history.facts.base parts.1.1)
    rw [(actual_summary run trace remaining state history values.1 values.2).1,result_byte,values.1,values.2] at accepted
    apply Sentinel.accepted_before_end run.a state.machine.mem (atIndex state.machine)
      (by have n := run.contract.1; change run.a.n ≤ 16777214 at n; omega)
      history.facts.padding accept zeroRejected lfRejected accepted
  · have summary := at_summary state.machine nowrap (by intro positive; exact False.elim (inside positive))
    rw [Word.execute_machine,summary.1,atResult,if_neg inside] at accepted
    have reject : accept (((0 : Addr).setWidth 8)) = false := zeroRejected
    exact False.elim (Bool.noConfusion (reject.symm.trans accepted))

theorem caller_letter_bound (run : Run 3) (trace : SourceTrace run) (remaining : List Arm64.Instr)
    (state : FragmentV1Machine.State) (history : History run trace remaining state)
    (path : Path run history.headCode (Reference.state 3 run.a run.target))
    (pc : state.machine.pc = run.a.imageBase+5068)
    (accepted : Spec.letter (((Word.execute (atPath (atInside state.machine)) state).machine.x 0).setWidth 8) = true) :
    (atIndex state.machine).toNat < run.a.n :=
  caller_accepted_bound run trace remaining state history path pc Spec.letter
    (by decide +kernel) (by decide +kernel) accepted

theorem caller_quote_next_bound (run : Run 3) (trace : SourceTrace run) (remaining : List Arm64.Instr)
    (state : FragmentV1Machine.State) (history : History run trace remaining state)
    (path : Path run history.headCode (Reference.state 3 run.a run.target))
    (pc : state.machine.pc = run.a.imageBase+5068)
    (quoted : ((Word.execute (atPath (atInside state.machine)) state).machine.x 0).setWidth 8 = 34) :
    (atIndex state.machine+1).toNat ≤ run.a.n := by
  have before := caller_accepted_bound run trace remaining state history path pc (fun byte => byte == 34)
    (by decide +kernel) (by decide +kernel) (by simp only [quoted,beq_self_eq_true])
  exact Sentinel.next_cursor_bound run.a
    (by have n := run.contract.1; change run.a.n ≤ 16777214 at n; omega) _ before

#print axioms caller_accepted_bound
#print axioms caller_letter_bound
#print axioms caller_quote_next_bound
end SDscan.Split.Line.Prior.ByteAt
