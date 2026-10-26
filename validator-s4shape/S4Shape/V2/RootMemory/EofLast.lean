import S4Shape.V2.RootMemory.EofScalar

-- @ref LLP 0002.003#118-s4-the-route — replay the final reserved EOF token through the exact scalar arguments and literal emit call.
namespace S4Shape.V2.RootMemory.EofLast
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootSplit PairedBlocks EofScalar
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def kindEnv (a : EntryInput) (s : LexState) (count consumed : Nat) : Symbolic.Env :=
  ("$callArgument331",u32 9)::Eof.inputs a s count consumed
def argsEnv (a : EntryInput) (s : LexState) (count consumed : Nat) : Symbolic.Env :=
  [("$callArgument333",u64 a.n),("$callArgument332",u64 a.n)] ++ kindEnv a s count consumed
def colEnv (a : EntryInput) (s : LexState) (count consumed : Nat) : Symbolic.Env :=
  ("$callArgument334",u64 1)::argsEnv a s count consumed

theorem kind (a : EntryInput) (s : LexState) (count consumed : Nat) :
    Block a Eof.eofKind EofCode.eofKind (EofPair.Pair a s count consumed 1)
      (At a s count consumed 1 (kindEnv a s count consumed) (Eof.inputs a s count consumed)) := by
  have block : Block a Eof.eofKind EofCode.eofKind
      (At a s count consumed 1 (Eof.inputs a s count consumed) (Eof.inputs a s count consumed))
      (At a s count consumed 1 (kindEnv a s count consumed) (Eof.inputs a s count consumed)) := by
    apply execute (next := s) (Eof.kind_exec (Eof.inputs a s count consumed))
      (show Symbolic.exec shapeRoot.locals Eof.scalarKeep Symbolic.noLengths
        (Eof.inputs a s count consumed) EofCode.eofKind = .ok (Eof.inputs a s count consumed,none) from rfl)
    all_goals first
      | exact fun _ _ h => ⟨h.bounded,h.credit⟩
      | simp [kindEnv,Eof.inputs,LexState.values,Symbolic.read,Option.toExcept]
  exact consequence block (fun _ _ h => ⟨h,h.inputs,EofPair.inputs_variant h.paired h.inputs⟩) (fun _ _ h => h)

theorem args (a : EntryInput) (s : LexState) (count consumed : Nat) :
    Block a Eof.lastArgs EofCode.lastArgs
      (At a s count consumed 1 (kindEnv a s count consumed) (Eof.inputs a s count consumed))
      (At a s count consumed 1 (argsEnv a s count consumed) (Eof.inputs a s count consumed)) := by
  apply execute (next := s) (Eof.last_args_exec a s count consumed)
    (show Symbolic.exec shapeRoot.locals Eof.scalarKeep Symbolic.noLengths
      (Eof.inputs a s count consumed) EofCode.lastArgs = .ok (Eof.inputs a s count consumed,none) from rfl)
  all_goals first
    | exact fun _ _ h => ⟨h.bounded,h.credit⟩
    | simp [argsEnv,kindEnv,Eof.inputs,LexState.values,Symbolic.read,Option.toExcept]

theorem col (a : EntryInput) (s : LexState) (count consumed : Nat) :
    Block a Eof.lastCol EofCode.lastCol
      (At a s count consumed 1 (argsEnv a s count consumed) (Eof.inputs a s count consumed))
      (At a s count consumed 1 (colEnv a s count consumed) (Eof.inputs a s count consumed)) := by
  apply execute (next := s) (Eof.last_col_exec (argsEnv a s count consumed))
    (show Symbolic.exec shapeRoot.locals Eof.scalarKeep Symbolic.noLengths
      (Eof.inputs a s count consumed) EofCode.lastCol = .ok (Eof.inputs a s count consumed,none) from rfl)
  all_goals first
    | exact fun _ _ h => ⟨h.bounded,h.credit⟩
    | simp [colEnv,argsEnv,kindEnv,Eof.inputs,LexState.values,Symbolic.read,Option.toExcept]

theorem emit (a : EntryInput) (s : LexState) (count consumed : Nat) (enabled : s.nref = 0) :
    Block a Eof.lastCall EofCode.lastCall
      (At a s count consumed 1 (colEnv a s count consumed) (Eof.inputs a s count consumed))
      (EofPair.Pair a (Eof.emitted s 1) count consumed 0) := by
  intro c d h
  have arguments : Inputs c [("$callArgument331",u32 9),("$callArgument332",u64 a.n),
      ("$callArgument333",u64 a.n),("$callArgument334",u64 1)] := by
    intro nv member
    apply h.2.1 nv
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl <;> simp [colEnv,argsEnv,kindEnv]
  obtain ⟨t,u,pathF,pathV,after,_,_,tailF,tailV⟩ := EofPair.call a
    {c with todo := .stmt Eof.lastCall :: c.todo} {d with todo := .stmt EofCode.lastCall :: d.todo}
    s count consumed 1 9 "$callArgument331" "$callArgument332" "$callArgument333" "$callArgument334"
    ⟨"lexer.lsr",325,5,[]⟩ (h.1.todo _ _) enabled (by omega) (by omega) arguments
    (by rw [Eof.last_call_shape]) (by rw [EofCode.last_call_shape])
  exact ⟨t,u,pathF,pathV,after,tailF,tailV⟩

theorem replay (a : EntryInput) (s : LexState) (count consumed : Nat) (enabled : s.nref = 0) :
    Block a Eof.last EofCode.last
      (At a s count consumed 1 (kindEnv a s count consumed) (Eof.inputs a s count consumed))
      (EofPair.Pair a (Eof.emitted s 1) count consumed 0) := by
  have result := seq (args a s count consumed)
    (seq (col a s count consumed) (emit a s count consumed enabled) at_stable at_stable) at_stable at_stable
  simpa only [Eof.last_shape,EofCode.last_shape] using result

#print axioms replay
end S4Shape.V2.RootMemory.EofLast
