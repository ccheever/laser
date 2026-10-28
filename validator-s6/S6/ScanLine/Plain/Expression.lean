import S6.ScanLine.Plain.Control

/-!
[inferred] Generic expression transitions retain unsigned primitive kinds and
reject source record construction in the endpoint-helper syntax closure.
-- @ref LLP 0002.003.001#8-the-s6-pilot — generic source return-kind adapter.
-/
namespace S6.ScanLine.Plain
open Validator Validator.Showcase.FragmentV1 S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
variable {m : Machine}

theorem field_read_impossible (context : ContextOK m.context)
    (run : (do getField (← machineRead m.context m.localLoans name) field) = .ok value) : False := by
  obtain ⟨record,read,selected⟩ := except_bind_ok run
  exact get_field_impossible (machine_read context read) selected

theorem len_read_ok (run : (do
    let value ← machineRead m.context m.localLoans name
    match value with
    | .buffer buffer => checkedInt .size buffer.length
    | _ => throw (Error.invalid "expected buffer")) = .ok value) : ValueOK value := by
  obtain ⟨descriptor,_,run⟩ := except_bind_ok run
  cases descriptor <;> try cases run
  exact checked_ok rfl run

theorem expression_step (context : ContextOK m.context) (stack : StackOK m.stack) (code : exprOK e = true) :
    MachineOK (machineStep fullLayouts fullProgram {m with control := .expression e}) := by
  cases e with
  | var name => exact accept_ok context stack (fun _ run => machine_read context run)
  | num kind n =>
    apply accept_ok context stack
    intro value run
    split at run <;> cases run
    exact nat_ok code
  | boolean flag => exact next_ok context stack True.intro
  | field name field => exact accept_ok context stack (fun _ run => False.elim (field_read_impossible context run))
  | len name => exact accept_ok context stack (fun _ run => len_read_ok run)
  | index buffer index => exact push_ok context stack rfl code
  | element buffer index field => exact push_ok context stack rfl code
  | recordIndex buffer index => contradiction
  | select e field => exact push_ok context stack True.intro code
  | someSize e => exact push_ok context stack True.intro code
  | noneSize => exact next_ok context stack True.intro
  | unary op e =>
    cases op <;> cases e <;> try exact push_ok context stack True.intro code
    exact accept_ok context stack (fun _ run => checked_ok code run)
  | cast e kind =>
    simp only [exprOK,Bool.and_eq_true] at code
    obtain ⟨expr,kind⟩ := code
    exact push_ok context stack kind expr
  | isNone e => exact push_ok context stack True.intro code
  | unwrap e => exact push_ok context stack True.intro code
  | tryU32 e => exact push_ok context stack True.intro code
  | group e | newline e => exact next_ok context stack code
  | binary op lhs rhs =>
    simp only [exprOK,Bool.and_eq_true] at code
    obtain ⟨left,right⟩ := code
    exact push_ok context stack right left
  | conditional test yes no =>
    simp only [exprOK,Bool.and_eq_true] at code
    exact push_ok context stack ⟨code.1.2,code.2⟩ code.1.1
  | matchNat e arms =>
    simp only [exprOK,Bool.and_eq_true] at code
    obtain ⟨expr,arms⟩ := code
    exact push_ok context stack arms expr
  | record name fields => contradiction
  | call name args =>
    simp only [exprOK,Bool.and_eq_true] at code
    obtain ⟨allowed,argsCode⟩ := code
    simp only [machineStep,Id.run,pure]
    cases found : fullProgram.find? (·.name == name) with
    | none => exact failed_ok context stack
    | some fn =>
      exact begin_arguments context stack (callable_body found allowed) argsCode (by intro pair member; cases member)

end S6.ScanLine.Plain
