import S4Shape.V2.RootJoint.CallsInoutEntry

-- @ref LLP 0002.003#118-s4-the-route — infer borrowed root partitions from the finite inout declarations of different helper layouts.
namespace S4Shape.V2.RootJoint.CallsReadTransport
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem binding_declaration {frame : Frame} {locals : List Local} (shape : frame.bindings.map (·.decl) = locals)
    (binding : frame.binding name = .ok b) : locals.find? (·.name == name) = some b.decl := by
  have found : frame.bindings.find? (·.decl.name == name) = some b := by
    cases h : frame.bindings.find? (·.decl.name == name) with
    | none => simp [Frame.binding,h,Option.toExcept] at binding
    | some e =>
      have eq : e = b := by simpa only [Frame.binding,h,Option.toExcept,Except.ok.injEq] using binding
      exact congrArg some eq
  rw [←shape,List.find?_map]
  simp only [Function.comp_def,found,Option.map_some]

theorem borrowed_roots_of_declarations (source : FrameReady fn c) (target : FrameReady vn d)
    (declarations : ∀ name ∈ inoutNames fn,
      ((fn.locals.find? (·.name == name)).map Local.root) = ((vn.locals.find? (·.name == name)).map Local.root)) :
    ∀ name ∈ inoutNames fn, ∀ b e, c.frame.binding name = .ok b → d.frame.binding name = .ok e →
      b.decl.root = e.decl.root := by
  intro name member b e first second
  have roots := declarations name member
  rw [binding_declaration source.2.2.1 first,binding_declaration target.2.2.1 second] at roots
  exact Option.some.inj roots

#print axioms borrowed_roots_of_declarations
end S4Shape.V2.RootJoint.CallsReadTransport
