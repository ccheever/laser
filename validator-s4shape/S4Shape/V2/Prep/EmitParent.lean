import S4Shape.V2.Prep.EmitReady
import S4Shape.V2.Prep.Inputs
import S4Shape.V2.Prep.Footprints

-- @ref LLP 0002.003#118-s4-the-route — reuse the two frozen emit preparations and state bundles at scan and root callers.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
set_option maxRecDepth 16384

inductive EmitParent where
  | scan | root

def EmitParent.fn : EmitParent → Function
  | .scan => LaserFragment.fn_934
  | .root => LaserFragment.fn_935

def EmitParent.stem : EmitParent → Name
  | .scan => "s@1319"
  | .root => "s@5117"

theorem EmitParent.bundle (parent : EmitParent) (live : LiveFrame parent.fn c) :
    ∃ slots, StateBundle c parent.stem slots := by
  cases parent
  · exact scan_state_bundle live
  · exact RootSplit.EofEmit.root_state_bundle live

theorem EmitParent.rank (parent : EmitParent) : 0 < callRank parent.fn.name := by cases parent <;> decide

theorem EmitParent.tokens (parent : EmitParent) : Param.buffer ⟨"toks","Token",true⟩ ∈ parent.fn.params := by
  cases parent <;> decide

theorem EmitParent.prepare (parent : EmitParent) (a : EntryInput) (c : Config) (slots : StateSlots)
    (arg0 arg1 arg2 arg3 : Name) (kind begin finish col : Nat)
    (read0 : c.frame.read c.state arg0 = .ok (u32 kind))
    (read1 : c.frame.read c.state arg1 = .ok (u64 begin))
    (read2 : c.frame.read c.state arg2 = .ok (u64 finish))
    (read3 : c.frame.read c.state arg3 = .ok (u64 col)) (tokens : Tokens a c)
    (bundle : StateBundle c parent.stem slots)
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell)
    (rank : 0 < callRank c.frame.function)
    (ranks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function) :
    prepareCall lexerS3 c [] "emit"
      [.buffer "toks",.value (.local arg0),.value (.local arg1),.value (.local arg2),.value (.local arg3),
        .inout (LexState.names parent.stem)] = .ok (emitCallee a c slots kind begin finish col) := by
  cases parent
  · exact emit_call_prepared a c slots arg0 arg1 arg2 arg3 kind begin finish col read0 read1 read2 read3 tokens bundle bounds rank ranks
  · exact RootSplit.IndentScan.root_emit_prepared a c slots arg0 arg1 arg2 arg3 kind begin finish col read0 read1 read2 read3 tokens bundle bounds rank ranks

theorem EmitParent.ready (parent : EmitParent) (a : EntryInput) (c : Config) (slots : StateSlots) (s : LexState)
    (kind begin finish col : Nat) (bundle : StateBundle c parent.stem slots) (holds : slots.Holds c.state s)
    (fresh : ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none)
    (rank : 0 < callRank c.frame.function) (ranks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function) :
    FrameReady LaserFragment.fn_933 (emitCallee a c slots kind begin finish col) := by
  cases parent
  · exact emit_ready a c slots s kind begin finish col bundle holds fresh rank ranks
  · exact RootSplit.IndentScan.root_emit_ready a c slots s kind begin finish col bundle holds fresh rank ranks

theorem EmitParent.inputs (parent : EmitParent) (bundle : StateBundle c parent.stem slots) (holds : slots.Holds c.state s) :
    Inputs (emitCallee a c slots kind begin finish col)
      ([("kind@937",u32 kind),("begin@948",u64 begin),("end@961",u64 finish),("col@972",u64 col)] ++ s.values "s@989") := by
  cases parent
  · exact emit_inputs bundle holds
  · exact RootSplit.IndentScan.root_emit_inputs bundle holds

#print axioms EmitParent.prepare
#print axioms EmitParent.ready
end S4Shape.Callee
