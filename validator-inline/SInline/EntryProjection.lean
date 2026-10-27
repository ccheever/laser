import SInline.Projection
import S4Shape.Local

/-!
[inferred] The frozen entry relation survives removal of only the added
private homes. Suspended callers, direct inout aliases and record roots retain
the original cell map. This lets the old V2 joint proof consume a projected
entry without prescribing equal private frame sizes.
-- @ref LLP 0002.003#118-s4-the-route — preserve the original EntryPair interface for V2 relation reuse.
-/
namespace SInline.EntryProjection
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000

 def pair (frozen old current : Function) (c d : Config) (visible : Addr → Prop)
    (function : current.name = old.name) (results : current.results = old.results)
    (params : current.params = old.params)
    (prefixEq : current.locals.take old.locals.length = old.locals)
    (declared : ∀ n ∈ old.params.flatMap paramNames, n ∈ old.locals.map (·.name))
    (entry : EntryPair frozen current visible c d) :
    EntryPair frozen old visible c (Projection.config old.locals.length d) := by
  let projected := Projection.config old.locals.length d
  have oldReady : FrameReady old projected := Projection.ready old current d function results params prefixEq declared entry.variantReady
  have oldParams : old.params = frozen.params := params.symm.trans entry.parameterModes
  have bindingEq : ∀ n ∈ old.locals.map (·.name), projected.frame.binding n = d.frame.binding n := by
    intro n member
    apply Projection.binding
    have namesEq := congrArg (List.map (fun decl : Local => decl.name)) oldReady.2.2.1
    simp only [List.map_map,Function.comp_def,projected,Projection.config,Projection.frame] at namesEq
    rw [namesEq]
    exact member
  have formalDeclared : ∀ n ∈ frozen.params.flatMap paramNames, n ∈ old.locals.map (·.name) := by
    intro n member
    exact declared n (by simpa only [oldParams] using member)
  have inoutDeclared : ∀ ns, Param.inout ns ∈ frozen.params → ∀ n ∈ ns, n ∈ old.locals.map (·.name) := by
    intro ns member n included
    exact formalDeclared n (List.mem_flatMap.mpr ⟨.inout ns,member,included⟩)
  have readEq : ∀ n ∈ old.locals.map (·.name), projected.frame.read projected.state n = d.frame.read d.state n := by
    intro n member
    simp only [Frame.read,bindingEq n member]
    rfl
  let cells : CellMap frozen c projected := {
    owns := entry.cells.owns
    rename := entry.cells.rename
    injective := entry.cells.injective
    callers := entry.cells.callers
    inouts := by
      intro ns member n included
      obtain ⟨b,e,found,target,owns,renamed⟩ := entry.cells.inouts ns member n included
      exact ⟨b,e,found,(bindingEq n (inoutDeclared ns member n included)).trans target,owns,renamed⟩
    bounds := entry.cells.bounds
    values := entry.cells.values
    publicOnly := entry.cells.publicOnly
    frozenSeparation := entry.cells.frozenSeparation
    variantSeparation := by
      intro b member cell owned same
      exact entry.cells.variantSeparation b (List.mem_of_mem_take member) cell owned same }
  refine {
    frozenReady := entry.frozenReady
    variantReady := oldReady
    parameterModes := oldParams
    frozenBindings := entry.frozenBindings
    variantBindings := ?_
    variantBufferDistinct := entry.variantBufferDistinct
    variantPrivateFresh := ?_
    variantCallerBounds := entry.variantCallerBounds
    formals := ?_
    buffers := entry.buffers
    constants := entry.constants
    cells := cells
    aliases := ?_
    memory := entry.memory }
  · intro b member
    have memberOld : b.decl ∈ old.locals := by
      rw [←oldReady.2.2.1]
      exact List.mem_map.mpr ⟨b,member,rfl⟩
    rw [bindingEq b.decl.name (List.mem_map.mpr ⟨b.decl,memberOld,rfl⟩)]
    exact entry.variantBindings b (List.mem_of_mem_take member)
  · intro caller member owned ownedMember privateCell privateMember private_
    exact entry.variantPrivateFresh caller member owned ownedMember privateCell
      (List.mem_of_mem_take privateMember) (by simpa only [inoutNames,params] using private_)
  · intro n member
    exact (entry.formals n member).trans (readEq n (formalDeclared n member)).symm
  · intro ns member x hx y hy b e b' e' bx by_ bx' by'
    apply entry.aliases ns member x hx y hy b e b' e' bx by_
    · exact (bindingEq x (inoutDeclared ns member x hx)).symm.trans bx'
    · exact (bindingEq y (inoutDeclared ns member y hy)).symm.trans by'

 def root (c d : Config) (visible : Addr → Prop)
    (entry : EntryPair LaserFragment.fn_935 inlineRoot visible c d) :
    EntryPair LaserFragment.fn_935 S4Shape.V2.shapeRoot visible c
      (Projection.config S4Shape.V2.shapeRoot.locals.length d) :=
  pair LaserFragment.fn_935 S4Shape.V2.shapeRoot inlineRoot c d visible rfl root_results root_params root_original_locals
    (by decide +kernel) entry

 def scan (c d : Config) (visible : Addr → Prop)
    (entry : EntryPair LaserFragment.fn_934 inlineScan visible c d) :
    EntryPair LaserFragment.fn_934 S4Shape.V2.shapeScan visible c
      (Projection.config S4Shape.V2.shapeScan.locals.length d) :=
  pair LaserFragment.fn_934 S4Shape.V2.shapeScan inlineScan c d visible rfl scan_results scan_params scan_original_locals
    (by decide +kernel) entry

#print axioms pair
#print axioms root
#print axioms scan
end SInline.EntryProjection
