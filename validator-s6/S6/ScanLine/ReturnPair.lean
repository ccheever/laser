import S6.ScanLine.CallReturn
import Validator.Showcase.LexerCore.TwoResults

/-!
[inferred] A generic bool/size pair return assigns the captured caller's two
real destinations. State bytes/init and both continuation stacks are explicit.
-- @ref LLP 0002.003.001#8-the-s6-pilot — two-result call return composition.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {c callee last : Config} {fn : Validator.Showcase.FragmentV1.Function} {target0 target1 : Binding}

def pairReturned (c last : Config) (target0 target1 : Binding) (tag : Bool) (payload : Nat) : Config :=
  ⟨(last.state.setCell target0.cell (.bool tag)).setCell target1.cell (u64 payload),c.frame,c.todo,c.callers⟩

theorem pair_return_step (body : Checked lexerS3 a fn.body callee .returned [.bool tag,u64 payload] last)
    (results : last.frame.results = [.bool,.int .w64 .unsigned .size])
    (callers : last.callers = (⟨c.frame,c.todo,[dst0,dst1]⟩ : Caller)::c.callers)
    (destination0 : c.frame.binding dst0 = .ok target0) (destination1 : c.frame.binding dst1 = .ok target1)
    (type0 : target0.decl.ty = .bool) (type1 : target1.decl.ty = .int .w64 .unsigned .size) :
    step lexerS3 last = .next (pairReturned c last target0 target1 tag payload) := by
  obtain ⟨es,rest,pending,evaluated⟩ : ∃ es rest,
      last.todo = .stmt (.ret es)::rest ∧ evalList last.frame last.state es = .ok [.bool tag,u64 payload] := by
    cases body.segment <;> exact ⟨_,_,by assumption,by assumption⟩
  have write0 : c.frame.write last.state dst0 (.bool tag) = .ok (last.state.setCell target0.cell (.bool tag)) := by
    simp [Frame.write,destination0,type0,Ty.accepts,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have write1 : c.frame.write (last.state.setCell target0.cell (.bool tag)) dst1 (u64 payload) =
      .ok ((last.state.setCell target0.cell (.bool tag)).setCell target1.cell (u64 payload)) := by
    simp [Frame.write,destination1,type1,u64,Ty.accepts,BEq.beq,instBEqWidth.beq,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have assigned := show assignValues c.frame last.state [dst0,dst1] [.bool tag,u64 payload] =
      .ok (pairReturned c last target0 target1 tag payload).state by
    simp only [assignValues,write0,write1,Bind.bind,Except.bind,Pure.pure,Except.pure,pairReturned]
  have returned : returnValues {last with todo := rest} [.bool tag,u64 payload] =
      .ok (.next (pairReturned c last target0 target1 tag payload)) := by
    have arity : [.bool tag,u64 payload].length = last.frame.results.length  := by rw [results]; rfl
    have typed : (last.frame.results.zip [.bool tag,u64 payload]).all (fun (ty,v) => ty.accepts v) = true := by rw [results]; rfl
    have result := return_frame last.frame (⟨c.frame,c.todo,[dst0,dst1]⟩ : Caller) c.callers last.state
      (pairReturned c last target0 target1 tag payload).state rest [.bool tag,u64 payload] arity typed assigned
    simpa only [callers,pairReturned] using result
  have actual := step_return lexerS3 {last with todo := rest} es [.bool tag,u64 payload] _ evaluated returned
  simpa only [←pending] using actual

theorem pair_read_first (destination : c.frame.binding dst0 = .ok target0) (different : target0.cell ≠ target1.cell) :
    (pairReturned c last target0 target1 tag payload).frame.read (pairReturned c last target0 target1 tag payload).state dst0 = .ok (.bool tag) := by
  simp [pairReturned,Frame.read,destination,State.setCell,different,Option.toExcept,Bind.bind,Except.bind]

theorem pair_read_last (destination : c.frame.binding dst1 = .ok target1) :
    (pairReturned c last target0 target1 tag payload).frame.read (pairReturned c last target0 target1 tag payload).state dst1 = .ok (u64 payload) :=
  CoreRules.read_setCell_same destination

#print axioms pair_return_step
end S6.ScanLine
