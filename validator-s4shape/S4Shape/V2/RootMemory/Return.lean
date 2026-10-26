import S4Shape.V2.RootMemory.PureSuffix
import Validator.Showcase.LexerCore.RootObservation.Code

-- @ref LLP 0002.003#118-s4-the-route — evaluate the quoted root's exact final count selection and return.
namespace S4Shape.V2.RootMemory.Return
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootSplit.Observation (env keep visibleCount)
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

def setup : Stmt := match shapeRoot.body with
  | .seq _ (.seq _ (.seq _ (.seq _ returned))) => returned
  | _ => .skip

theorem setup_shape : setup =
  .seq (.seq (.ite (.seq .skip .skip)
    (.binary .eq .unsigned (.local "s@5117.nref") (.lit (u64 0)))
    (.assign "$ifResult335" (.local "s@5117.ntok"))
    (.assign "$ifResult335" (.lit (u64 0)))) .skip)
    (.seq .skip (.seq .skip
      (.ret [.local "$ifResult335",.local "s@5117.nref",.local "consumed@5293"]))) := rfl

def finalEnv (s : LexState) (consumed : Nat) : Symbolic.Env :=
  ("$ifResult335",u64 (visibleCount s)) :: env s consumed

private theorem declaration : shapeRoot.locals.find? (fun d => decide (d.name = "$ifResult335")) =
    some ⟨"$ifResult335",.int .w64 .unsigned .size,"$ifResult335"⟩ := rfl

theorem setup_exec (s : LexState) (consumed : Nat) (nref : s.nref < 2^64) :
    Symbolic.exec shapeRoot.locals keep Symbolic.noLengths (env s consumed) setup =
      .ok (finalEnv s consumed,some [u64 (visibleCount s),u64 s.nref,u64 consumed]) := by
  have bits : (BitVec.ofNat 64 s.nref = 0#64) ↔ s.nref = 0 := by
    constructor
    · intro h
      have hn := congrArg BitVec.toNat h
      simpa [BitVec.toNat_ofNat,Nat.mod_eq_of_lt nref] using hn
    · intro h
      simp [h]
  rw [setup_shape]
  simp only [Symbolic.exec,Symbolic.eval,env,Symbolic.read,List.find?,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure,declaration,keep,List.mem_cons,
    List.not_mem_nil,or_false,Ty.accepts,u64,BEq.beq,instBEqWidth.beq,Width.bits,Value.asBool]
  by_cases zero : s.nref = 0 <;>
    simp [zero,bits,finalEnv,visibleCount,env,Symbolic.evalList,Symbolic.eval,Symbolic.read,
      List.find?,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,u64,
      Width.bits,BEq.beq,evalBinary,instBEqBinOp.beq,BinOp.ctorIdx]

/-- This is an unconditional semantic theorem about the final literal subtree.
Its inputs are three current scalar reads and ordinary frame readiness. -/
theorem literal_suffix (a : EntryInput) (d : Config) (s : LexState) (consumed : Nat)
    (live : LiveFrame shapeRoot d) (agree : Symbolic.Agrees d.frame d.state (env s consumed))
    (todo : d.todo = [.stmt setup]) (callers : d.callers = []) (nref : s.nref < 2^64) :
    ∃ fuel result, run shapeProgram fuel d = result ∧
      result.outcome = .returned [u64 (visibleCount s),u64 s.nref,u64 consumed] ∧
      AccessSafe shapeProgram a fuel d ∧
      ImmutablePreserved shapeProgram a d.state.mem result.config.state.mem ∧
      Effect shapeRoot d result.config (fun _ => False) [] := by
  apply pure_return_suffix shapeProgram a shapeRoot d setup (env s consumed)
    (finalEnv s consumed) keep _ live
  · have params : shapeRoot.params.flatMap paramNames = ["n@4773","tok_cap@4807"] := rfl
    intro name member
    rw [params] at member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl <;> simp [keep]
  · exact agree
  · exact setup_exec s consumed nref
  · exact todo
  · exact callers
  · rfl
  · simp [shape_root_results,Ty.accepts,u64,BEq.beq,instBEqWidth.beq]

#print axioms setup_shape
#print axioms setup_exec
#print axioms literal_suffix
end S4Shape.V2.RootMemory.Return
