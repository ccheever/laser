import S4Shape.V2.Boundary
import Validator.Lower.FragmentV1.Simulation.Boundary.EntrySource

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — source entry allocates cells without inspecting arbitrary memory outside contractual regions.
namespace S4Shape.V2
open Validator Showcase.FragmentV1
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000

private theorem write_memory (frame : Frame) (s : State) (m : Mem) (name : Name) (v : Value) :
    frame.write {s with mem := m} name v =
      (frame.write s name v).map (fun t => {t with mem := m}) := by
  unfold Frame.write
  cases hb : frame.binding name <;> simp only [Bind.bind,Except.bind]
  · rfl
  · split <;> rfl

private theorem writes_memory (frame : Frame) (inputs : List (Name × Value)) (s : State) (m : Mem) :
    inputs.foldlM (fun s p => frame.write s p.1 p.2) {s with mem := m} =
      (inputs.foldlM (fun s p => frame.write s p.1 p.2) s).map (fun t => {t with mem := m}) := by
  induction inputs generalizing s with
  | nil => rfl
  | cons input inputs ih =>
    simp only [List.foldlM,write_memory]
    cases first : frame.write s input.1 input.2 with
    | error message => rfl
    | ok next =>
      simpa only [Except.map,Bind.bind,Except.bind] using ih next

private theorem allocation_memory (fn : Function) (s : State) (m : Mem) :
    allocateFrame fn {s with mem := m} =
      (allocateFrame fn s).map (fun pair => (pair.1,{pair.2 with mem := m})) := by
  cases names : distinct (fn.locals.map (·.name)) <;>
    cases locals : fn.locals.all (·.ty.valid) <;> cases results : fn.results.all Ty.valid <;>
    simp [allocateFrame,names,locals,results,Except.map] <;> rfl

private def checkParameters (frame : Frame) (s : State) (params : List Param) : EvalM PUnit :=
  forIn params PUnit.unit fun param _ => do
    match param with
    | .value n => discard (frame.read s n)
    | .inout ns => for n in ns do discard (frame.read s n)
    | .buffer spec =>
      let b ← frame.buffer spec.name
      if b.layout != spec.layout || b.writable != spec.writable then throw "entry buffer mode/layout"
    pure (.yield PUnit.unit)

private theorem check_parameters_memory (frame : Frame) (s : State) (m : Mem) (params : List Param) :
    checkParameters frame {s with mem := m} params = checkParameters frame s params := by rfl

theorem start_memory (p : Program) (name : Name) (inputs : List (Name × Value))
    (buffers : List Buffer) (m n : Mem) (initialized : Addr → Bool) :
    start p name inputs buffers n initialized =
      (start p name inputs buffers m initialized).map (fun c => {c with state := {c.state with mem := n}}) := by
  unfold start
  cases lookup : p.function name <;> simp only [Bind.bind,Except.bind]
  · rfl
  · split
    · rfl
    · rename_i fn good
      have allocation := allocation_memory fn ({mem := m,initialized} : State) n
      change allocateFrame fn ({mem := n,initialized} : State) = _ at allocation
      rw [allocation]
      cases allocated : allocateFrame fn ({mem := m,initialized} : State) with
      | error message => rfl
      | ok pair =>
        rcases pair with ⟨frame,state⟩
        simp only [Except.map,Bind.bind,Except.bind]
        rw [writes_memory]
        cases written : inputs.foldlM (fun s p => Frame.write {frame with buffers} s p.1 p.2) state with
        | error message => rfl
        | ok final =>
          simp only [Except.map,Bind.bind,Except.bind]
          change (do let _ ← checkParameters {frame with buffers} {final with mem := n} fn.params
                     pure ({state := {final with mem := n},frame := {frame with buffers},todo := [.stmt fn.body]} : Config)) =
            (do let _ ← checkParameters {frame with buffers} final fn.params
                pure ({state := final,frame := {frame with buffers},todo := [.stmt fn.body]} : Config)).map _
          rw [check_parameters_memory]
          cases checkParameters {frame with buffers} final fn.params <;> rfl

theorem entry_start_memory (p : Program) (a : EntryInput) (m n : Mem) :
    entryStart p a n = (entryStart p a m).map (fun c => {c with state := {c.state with mem := n}}) := by
  unfold entryStart startChecked
  cases validated : p.validate <;> simp only [Bind.bind,Except.bind]
  · rfl
  · exact start_memory p _ _ _ m n _

#print axioms entry_start_memory
end S4Shape.V2
