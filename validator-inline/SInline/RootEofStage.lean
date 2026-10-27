import SInline.RootEofSuccess
import SInline.RootSuppressedEof

-- @ref LLP 0002.003#118-s4-the-route — close the EOF semantic stage, including suppression, arbitrary dedents and the reserved final token.
namespace SInline.RootEofStage
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape S4Shape.V2.RootMemory RootSplit RootPairedBlocks RootEofScalar
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

private theorem u64_injective {n m : Nat} (hn : n < 2^64) (hm : m < 2^64) (equal : u64 n = u64 m) : n = m := by
  have bits : BitVec.ofNat 64 n = BitVec.ofNat 64 m := eq_of_heq (Value.bits.inj equal).2
  have numbers := congrArg BitVec.toNat bits
  simpa only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt hn,Nat.mod_eq_of_lt hm] using numbers

theorem replay (a : EntryInput) (c d : Config) (facts : RootCheckpoints.Facts a .eof c d) :
    ∃ t u, Nonempty (RootCheckpoints.Chunk a c d t u) ∧ RootCheckpoints.Facts a .returned t u := by
  have original := facts
  have source := facts.source
  have pair := facts.pair
  have todoV := facts.todo
  obtain ⟨s,count,consumed,current,line,base,consumedBound,full,stack,budget,consumedRead,todoF⟩ := source
  have credit : Credit a s.ntok count := by
    rcases budget.2.2.2 with ⟨bound,capacity⟩
    change s.ntok + ((count-1) + pendingNewline {s with base := consumed} + 2*(a.n-consumed) + 1) ≤ 2*a.n+1 at bound
    exact ⟨by omega,capacity⟩
  have ready : Eof.Ready a c s count consumed count := ⟨current,stack,consumedRead,credit⟩
  have bound : s.nref < 2^64 := by have := ready.bounded.2.1; omega
  by_cases enabled : s.nref = 0
  · have initial : RootEofPair.Pair a s count consumed count c d :=
      ⟨current.1,ready.live,current.2.2.1,ready.bounded,credit,ready.reads,pair,facts.live⟩
    obtain ⟨t,u,⟨pathF⟩,⟨pathV⟩,after,tailF,tailV⟩ := RootEofSuccess.eof a s count consumed enabled line stack.1 stack.2.1
      {c with todo := [.stmt RootSplit.returnSetup]} {d with todo := [.stmt Return.setup]}
      (initial.todo _ _)
    change c.todo = [.stmt RootSplit.eof,.stmt RootSplit.returnSetup] at todoF
    change d.todo = [.stmt RootCode.eof,.stmt Return.setup] at todoV
    have frozen : FrozenEmit.SourcePrefix (rootWrites a) c t := by
      simpa only [Split.restore_todo todoF] using pathF
    have variant : RootPath.Prefix (rootWrites a) d u := by
      simpa only [Split.restore_todo todoV] using pathV
    have positive : 0 < frozen.count := by
      cases number : frozen.count with
      | zero =>
        have same : c = t := by
          have path := frozen.path
          rw [number] at path
          cases path
          rfl
        have impossible := todoF.symm.trans ((congrArg Config.todo same).trans tailF)
        have lengths := congrArg List.length impossible
        change 2 = 1 at lengths
        omega
      | succ n => omega
    refine ⟨t,u,⟨⟨frozen.count,positive,frozen.path,variant⟩⟩,?_,?_,after.variantLive,tailV,trivial⟩
    · refine ⟨Eof.emitted (led s) count,consumed,after.live,after.callers,?_,tailF,?_⟩
      · intro nv member
        apply after.inputs nv
        simp only [RootSplit.Observation.env,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl | rfl | rfl <;> simp [Eof.inputs,LexState.values]
      · simpa [Eof.emitted,led,enabled]
    · refine ⟨after.paired.memory,after.paired.buffers,after.paired.live,after.paired.callers,?_,after.paired.bufferDistinct⟩
      intro name member
      apply after.paired.reads name
      simp only [Stages.readNames,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl <;> simp [Stages.readNames,Stages.coreNames]
  · apply RootSuppressedEof.replay a c d original
    intro zero
    have nref := ready.reads ("s@5117.nref",u64 s.nref) (by simp [Eof.inputs,LexState.values])
    exact enabled (u64_injective bound (by omega) (Except.ok.inj (nref.symm.trans zero)))

#print axioms replay
end SInline.RootEofStage
