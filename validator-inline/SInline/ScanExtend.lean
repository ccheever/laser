import SInline.HomeExtension.ReadPath
import SInline.ProjectionObservations
import SInline.ReadRoots

-- @ref LLP 0002.003#118-s4-the-route — reuse V2 read-only interiors with actual inline states and the existing 88-local projection.
namespace SInline.ScanExtend
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
open S4Shape.V2.RootJoint.CallsReadTransport
set_option maxRecDepth 1000000
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 def detach (actual : Config) : Config :=
   {Projection.config S4Shape.V2.shapeScan.locals.length actual with callers := []}
 def restore (actual old : Config) : Config :=
   {old with frame := actual.frame,callers := actual.callers}

 theorem old_shape (live : LiveFrame inlineScan actual) :
    (detach actual).frame.bindings.map (·.decl) = S4Shape.V2.shapeScan.locals :=
   (Projection.scan_live actual live).shape

 theorem homes (actual : Config) : HomeExtension.Homes (detach actual).frame actual.frame [] :=
   ⟨fun name binding found => ProjectionObservations.binding _ _ name binding found,
     by simp,rfl⟩

 theorem declared {readonly : List Name} (live : LiveFrame inlineScan actual)
    (names : ∀ name ∈ readonly, name ∈ S4Shape.V2.shapeScan.locals.map Local.name) :
    ∀ name ∈ readonly, ∃ binding, (detach actual).frame.binding name = .ok binding := by
   intro name member
   apply ReadRoots.binding_exists
   have shape := congrArg (List.map Local.name) (old_shape live)
   simp only [List.map_map,Function.comp_def] at shape
   rw [shape]
   exact names name member

 theorem positive_shape : HomeExtension.PositiveFrames S4Shape.V2.shapeProgram := by
   have all : S4Shape.V2.shapeProgram.functions.all (fun fn => decide (0 < fn.locals.length)) = true := by decide +kernel
   intro name fn lookup
   exact of_decide_eq_true (List.all_eq_true.mp all fn (Frames.function_lookup _ _ _ lookup).1)

 theorem positive_inline : HomeExtension.PositiveFrames inlineProgram := by
   have all : inlineProgram.functions.all (fun fn => decide (0 < fn.locals.length)) = true := by decide +kernel
   intro name fn lookup
   exact of_decide_eq_true (List.all_eq_true.mp all fn (Frames.function_lookup _ _ _ lookup).1)

 theorem read_path {readonly : List Name} (live : LiveFrame inlineScan actual)
    (names : ∀ name ∈ readonly, name ∈ S4Shape.V2.shapeScan.locals.map Local.name)
    (path : CoreRules.ReadPath S4Shape.V2.shapeProgram a readonly (detach actual) old) :
    CoreRules.ReadPath inlineProgram a readonly actual (restore actual old) := by
   have lifted := HomeExtension.restore_read_path (homes actual)
     (fun b member => List.mem_of_mem_take member) (declared live names)
     (layouts_eq.trans S4Shape.V2.layouts_eq.symm) RootPath.regions
     positive_shape positive_inline rfl actual.callers path
   have initial : withCallers actual.callers (HomeExtension.widen actual.frame (detach actual)) = actual := by
     cases actual; rfl
   rw [initial] at lifted
   exact lifted

 theorem scoped_read_path {readonly : List Name} (live : LiveFrame inlineScan actual)
    (names : ∀ name ∈ readonly, name ∈ S4Shape.V2.shapeScan.locals.map Local.name)
    (path : CoreRules.ReadPath S4Shape.V2.shapeProgram a readonly
      (Projection.config S4Shape.V2.shapeScan.locals.length actual) old) :
    CoreRules.ReadPath inlineProgram a readonly actual (restore actual old) := by
   have lifted := HomeExtension.balanced_read_path
     (c := Projection.config S4Shape.V2.shapeScan.locals.length actual) (homes actual)
     (fun b member => List.mem_of_mem_take member) (declared live names)
     (layouts_eq.trans S4Shape.V2.layouts_eq.symm) RootPath.regions positive_shape path
   have initial : HomeExtension.widen actual.frame (Projection.config S4Shape.V2.shapeScan.locals.length actual) = actual := by
     cases actual; rfl
   rw [initial] at lifted
   have callers := (HomeExtension.path path).callers
   change old.callers = actual.callers at callers
   simpa only [restore,HomeExtension.widen,callers] using lifted

 theorem read (live : LiveFrame inlineScan actual)
    (member : name ∈ S4Shape.V2.shapeScan.locals.map Local.name)
    (oldFrame : old.frame = (detach actual).frame) :
    (restore actual old).frame.read (restore actual old).state name = old.frame.read old.state name := by
   obtain ⟨binding,found⟩ := declared live (readonly := [name]) (by simpa using member) name (by simp)
   rw [oldFrame]
   exact HomeExtension.read_eq (homes actual) found old.state

#print axioms read_path
end SInline.ScanExtend
