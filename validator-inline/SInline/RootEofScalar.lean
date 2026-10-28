import SInline.RootPairedBlocks
import SInline.RootEofCode

-- @ref LLP 0002.003#118-s4-the-route — execute the finite EOF groups with distinct source/literal environments.
namespace SInline.RootEofScalar
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape S4Shape.V2.RootMemory RootSplit RootPairedBlocks
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def At (a : EntryInput) (s : LexState) (count consumed available : Nat)
    (envF envV : Symbolic.Env) (c d : Config) : Prop :=
  RootEofPair.Pair a s count consumed available c d ∧ Inputs c envF ∧ Inputs d envV

theorem at_stable : Stable (At a s count consumed available envF envV) := by
  intro c d tasksF tasksV h
  exact ⟨h.1.todo tasksF tasksV,h.2⟩

def LoopPair (a : EntryInput) (s : LexState) (count consumed available i : Nat) :=
  At a s count consumed available (Eof.loopEnv a s count consumed i) (RootEofCode.loopEnv a s count consumed i)

theorem execute
    (execF : Symbolic.exec LaserFragment.fn_935.locals Eof.scalarKeep Symbolic.noLengths envF stmtF = .ok (outF,none))
    (execV : Symbolic.exec S4Shape.V2.shapeRoot.locals Eof.scalarKeep Symbolic.noLengths envV stmtV = .ok (outV,none))
    (coreF : ∀ nv ∈ Eof.inputs a next count consumed, Symbolic.read outF nv.1 = .ok nv.2)
    (coreV : ∀ nv ∈ Eof.inputs a next count consumed, Symbolic.read outV nv.1 = .ok nv.2)
    (lookupF : ∀ nv ∈ targetF, Symbolic.read outF nv.1 = .ok nv.2)
    (lookupV : ∀ nv ∈ targetV, Symbolic.read outV nv.1 = .ok nv.2)
    (resources : ∀ c d, RootEofPair.Pair a s count consumed available c d →
      next.Bounded a ∧ Credit a next.ntok nextAvailable) :
    Block a stmtF stmtV (At a s count consumed available envF envV)
      (At a next count consumed nextAvailable targetF targetV) := by
  intro c d h
  have bounds := resources c d h.1
  obtain ⟨t,u,pathF,pathV,after,tailF,tailV⟩ := RootPairedBlocks.scalar a s next count consumed available nextAvailable
    stmtF stmtV envF envV outF outV execF execV coreF coreV bounds.1 bounds.2 c d h
  exact ⟨t,u,pathF,pathV,⟨after.1,inputs_of_agrees after.2.1 lookupF,
    inputs_of_agrees after.2.2 lookupV⟩,tailF,tailV⟩

def led (s : LexState) : LexState := {s with line := s.line+1}

theorem lead (a : EntryInput) (s : LexState) (count consumed available : Nat) (line : s.line ≤ a.n) :
    Block a Eof.lead RootEofCode.lead (RootEofPair.Pair a s count consumed available)
      (At a (led s) count consumed available
        (("$rangeStart324",u64 1)::("$rangeEnd325",u64 count)::Eof.inputs a (led s) count consumed)
        (("$rangeEnd325",u64 count)::Eof.inputs a (led s) count consumed)) := by
  intro c d h
  have maxInput : a.n ≤ 16777214 := h.buffers.1.1.1
  have bounded : (led s).Bounded a := by
    rcases h.bounded with ⟨ntok,nref,depth,_,base,seen,first,second⟩
    exact ⟨ntok,nref,depth,by dsimp [led]; omega,base,seen,first,second⟩
  have block := execute (a := a) (s := s) (count := count) (consumed := consumed) (available := available) (next := led s) (nextAvailable := available)
    (Eof.lead_exec a s count consumed (by omega)) (RootEofCode.lead_exec a s count consumed (by omega))
    (by simp [led,Eof.leadEnv,Eof.inputs,LexState.values,Symbolic.read,Option.toExcept])
    (by simp [led,RootEofCode.leadEnv,Eof.inputs,LexState.values,Symbolic.read,Option.toExcept])
    (targetF := ("$rangeStart324",u64 1)::("$rangeEnd325",u64 count)::Eof.inputs a (led s) count consumed)
    (targetV := ("$rangeEnd325",u64 count)::Eof.inputs a (led s) count consumed)
    (by simp [led,Eof.leadEnv,Eof.inputs,LexState.values,Symbolic.read,Option.toExcept])
    (by simp [led,RootEofCode.leadEnv,Eof.inputs,LexState.values,Symbolic.read,Option.toExcept])
    (fun _ _ h => ⟨bounded,h.credit⟩)
  exact block c d ⟨h,h.inputs,RootEofPair.inputs_variant h.paired h.inputs⟩

theorem cursor (a : EntryInput) (s : LexState) (count consumed available : Nat) :
    Block a Eof.cursorSetup RootEofCode.cursorSetup
      (At a s count consumed available
        (("$rangeStart324",u64 1)::("$rangeEnd325",u64 count)::Eof.inputs a s count consumed)
        (("$rangeEnd325",u64 count)::Eof.inputs a s count consumed))
      (LoopPair a s count consumed available 1) := by
  apply execute (next := s)
    (Eof.cursor_exec (("$rangeEnd325",u64 count)::Eof.inputs a s count consumed))
    (RootEofCode.cursor_exec (("$rangeEnd325",u64 count)::Eof.inputs a s count consumed))
  all_goals first
    | exact fun _ _ h => ⟨h.bounded,h.credit⟩
    | simp [Eof.loopEnv,RootEofCode.loopEnv,Eof.inputs,LexState.values,Symbolic.read,Option.toExcept]

def argsEnv0 (a : EntryInput) (s : LexState) (count consumed i : Nat) : Symbolic.Env :=
  [("$callArgument329",u64 a.n),("$callArgument328",u64 a.n),("$callArgument327",u32 8)] ++
    Eof.loopEnv a s count consumed i

def argsEnv (a : EntryInput) (s : LexState) (count consumed i : Nat) : Symbolic.Env :=
  ("$callArgument330",u64 1)::argsEnv0 a s count consumed i

theorem args (a : EntryInput) (s : LexState) (count consumed available i : Nat) :
    Block a Eof.args RootEofCode.args (LoopPair a s count consumed available i)
      (At a s count consumed available (argsEnv0 a s count consumed i) (RootEofCode.loopEnv a s count consumed i)) := by
  apply execute (next := s) (Eof.args_exec a s count consumed i)
    (show Symbolic.exec S4Shape.V2.shapeRoot.locals Eof.scalarKeep Symbolic.noLengths
      (RootEofCode.loopEnv a s count consumed i) RootEofCode.args =
      .ok (RootEofCode.loopEnv a s count consumed i,none) from rfl)
  all_goals first
    | exact fun _ _ h => ⟨h.bounded,h.credit⟩
    | simp [argsEnv0,Eof.loopEnv,RootEofCode.loopEnv,Eof.inputs,LexState.values,Symbolic.read,Option.toExcept]

theorem col (a : EntryInput) (s : LexState) (count consumed available i : Nat) :
    Block a Eof.argCol RootEofCode.argCol
      (At a s count consumed available (argsEnv0 a s count consumed i) (RootEofCode.loopEnv a s count consumed i))
      (At a s count consumed available (argsEnv a s count consumed i) (RootEofCode.loopEnv a s count consumed i)) := by
  apply execute (next := s) (Eof.col_exec (argsEnv0 a s count consumed i))
    (show Symbolic.exec S4Shape.V2.shapeRoot.locals Eof.scalarKeep Symbolic.noLengths
      (RootEofCode.loopEnv a s count consumed i) RootEofCode.argCol =
      .ok (RootEofCode.loopEnv a s count consumed i,none) from rfl)
  all_goals first
    | exact fun _ _ h => ⟨h.bounded,h.credit⟩
    | simp [argsEnv,argsEnv0,Eof.loopEnv,RootEofCode.loopEnv,Eof.inputs,LexState.values,Symbolic.read,Option.toExcept]

theorem increment (a : EntryInput) (s : LexState) (count consumed available i : Nat) (bound : i ≤ 5793) :
    Block a Eof.increment RootEofCode.increment
      (LoopPair a s count consumed available i) (LoopPair a s count consumed available (i+1)) := by
  apply execute (next := s)
    (Eof.increment_exec ([("$rangeStart324",u64 1),("$rangeEnd325",u64 count)] ++ Eof.inputs a s count consumed) i bound)
    (RootEofCode.increment_exec (("$rangeEnd325",u64 count)::Eof.inputs a s count consumed) i bound)
  all_goals first
    | exact fun _ _ h => ⟨h.bounded,h.credit⟩
    | simp [Eof.loopEnv,RootEofCode.loopEnv,Eof.inputs,LexState.values,Symbolic.read,Option.toExcept]

#print axioms lead
#print axioms cursor
#print axioms args
#print axioms increment
end SInline.RootEofScalar
