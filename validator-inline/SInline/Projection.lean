import SInline.QuoteChecks
import SInline.Operational
import Validator.Showcase.LexerCore.LiveFrame

/-!
[inferred] The old caller declarations are a prefix of the enlarged frame.
Projection discards only the cloned homes. It keeps the actual state, buffer
bindings and caller stack, so old named reads and live-frame facts can be
consumed by V2's existing joint relations.
-- @ref LLP 0002.003#118-s4-the-route — reuse old caller relations by projecting the enlarged private frame.
-/
namespace SInline.Projection
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

 def frame (count : Nat) (f : Frame) : Frame := {f with bindings := f.bindings.take count}
 def config (count : Nat) (c : Config) : Config := {c with frame := frame count c.frame}

 theorem binding (count : Nat) (f : Frame) (name : Name)
    (member : name ∈ (f.bindings.take count).map (fun b => b.decl.name)) :
    (frame count f).binding name = f.binding name := by
  rcases f with ⟨fn,bindings,buffers,results⟩
  induction bindings generalizing count with
  | nil => simp at member
  | cons first rest ih =>
    cases count with
    | zero => simp at member
    | succ count =>
      by_cases same : first.decl.name == name
      · simp only [frame,Frame.binding,List.take_succ_cons,List.find?_cons,same,↓reduceIte]
      · have later : name ∈ (rest.take count).map (fun b => b.decl.name) := by
          simpa only [List.take_succ_cons,List.map_cons,List.mem_cons,beq_iff_eq] using
            (show name ≠ first.decl.name ∧ name ∈ (rest.take count).map (fun b => b.decl.name) from
              ⟨by intro equal; exact same (by simp [equal]),by
                simp only [List.take_succ_cons,List.map_cons,List.mem_cons] at member
                exact member.resolve_left (by intro equal; exact same (by simp [equal]))⟩).2
        simpa only [frame,Frame.binding,List.take_succ_cons,List.find?_cons,same,↓reduceIte] using ih count later

 theorem read (count : Nat) (f : Frame) (s : State) (name : Name)
    (member : name ∈ (f.bindings.take count).map (fun b => b.decl.name)) :
    (frame count f).read s name = f.read s name := by
  simp only [Frame.read,binding count f name member]

 theorem buffer (count : Nat) (f : Frame) (name : Name) :
    (frame count f).buffer name = f.buffer name := rfl

 theorem live (old current : Function) (c : Config)
    (function : current.name = old.name) (results : current.results = old.results)
    (prefixEq : current.locals.take old.locals.length = old.locals)
    (h : LiveFrame current c) : LiveFrame old (config old.locals.length c) := by
  have shape : (frame old.locals.length c.frame).bindings.map (·.decl) = old.locals := by
    change (c.frame.bindings.take old.locals.length).map (·.decl) = old.locals
    rw [List.map_take,h.shape,prefixEq]
  refine ⟨h.function.trans function,h.results.trans results,shape,?_,?_,?_,h.fresh,?_⟩
  · unfold CellDistinct at *
    exact h.distinct.sublist ((List.take_sublist old.locals.length c.frame.bindings).map (fun b => b.cell))
  · intro b member
    exact h.bounds b (List.mem_of_mem_take member)
  · intro b member d other
    exact h.roots b (List.mem_of_mem_take member) d (List.mem_of_mem_take other)
  · intro caller member
    rw [←function]
    exact h.callers caller member

 theorem ready (old current : Function) (c : Config)
    (function : current.name = old.name) (results : current.results = old.results)
    (params : current.params = old.params)
    (prefixEq : current.locals.take old.locals.length = old.locals)
    (declared : ∀ n ∈ old.params.flatMap paramNames, n ∈ old.locals.map (·.name))
    (h : FrameReady current c) : FrameReady old (config old.locals.length c) := by
  have oldLive := live old current c function results prefixEq h.live
  refine ⟨oldLive.function,oldLive.results,oldLive.shape,oldLive.distinct,?_,oldLive.roots,?_,?_,
    oldLive.fresh,oldLive.callers⟩
  · intro b member
    exact h.2.2.2.2.1 b (List.mem_of_mem_take member)
  · intro n member
    obtain ⟨value,read⟩ := h.2.2.2.2.2.2.1 n (by simpa only [params] using member)
    refine ⟨value,?_⟩
    change (frame old.locals.length c.frame).read c.state n = .ok value
    rw [Projection.read]
    · exact read
    · have shape := oldLive.shape
      have namesEq := congrArg (List.map (fun d : Local => d.name)) shape
      simp only [List.map_map,Function.comp_def,config,frame] at namesEq
      rw [namesEq]
      exact declared n member
  · intro b member outside
    apply h.2.2.2.2.2.2.2.1 b (List.mem_of_mem_take member)
    simpa only [params] using outside

 theorem scan_live (c : Config) (h : LiveFrame inlineScan c) :
    LiveFrame S4Shape.V2.shapeScan (config S4Shape.V2.shapeScan.locals.length c) :=
  live S4Shape.V2.shapeScan inlineScan c rfl scan_results scan_original_locals h

 theorem root_live (c : Config) (h : LiveFrame inlineRoot c) :
    LiveFrame S4Shape.V2.shapeRoot (config S4Shape.V2.shapeRoot.locals.length c) :=
  live S4Shape.V2.shapeRoot inlineRoot c rfl root_results root_original_locals h

 theorem named_read (old current : Function) (c : Config)
    (prefixEq : current.locals.take old.locals.length = old.locals)
    (shape : c.frame.bindings.map (·.decl) = current.locals)
    (name : Name) (member : name ∈ old.locals.map (·.name)) :
    (config old.locals.length c).frame.read c.state name = c.frame.read c.state name := by
  apply read
  have declarations : (c.frame.bindings.take old.locals.length).map (·.decl) = old.locals := by
    rw [List.map_take,shape,prefixEq]
  have namesEq := congrArg (List.map (fun d : Local => d.name)) declarations
  simp only [List.map_map,Function.comp_def] at namesEq
  rw [namesEq]
  exact member

#print axioms live
#print axioms root_live
end SInline.Projection
