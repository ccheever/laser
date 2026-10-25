import Validator.Lower.FragmentV1.SyntaxEq

/-!
[inferred] Local strengthening for the continuation gap: reflect the complete
rank-erased task stack at each structural node, and retain suspended callers'
call destinations and full continuations. The authorized Interface remains
unchanged; this is the proposed runtime invariant for later composition.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — structural labels identify full continuations, not just task heads.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace ControlContext

/-- Rank lists are interpreter ghosts; every other task field is retained. -/
def point : Task → ControlPoint
  | .stmt s => .statement s
  | .branch c y n => .branch c y n
  | .loopHead p c a b _ => .loopHead p c a b
  | .loopTest p c a b _ => .loopTest p c a b
  | .loopBreak a => .loopBreak a
  | .loopNext p c a b _ => .loopNext p c a b

structure Node where
  path : List Nat
  source : ControlPoint
  tail : List ControlPoint

def Node.matches (node : Node) (todo : List Task) : Prop :=
  match node.source with
  | .endFunction => todo = []
  | source => todo.map point = source :: node.tail

/-- This is independent of code layout and finite IR execution. -/
def statement (path : List Nat) (tail : List ControlPoint) (stmt : Stmt) : List Node :=
  ⟨path,.statement stmt,tail⟩ ::
  match stmt with
  | .seq first second =>
    statement (path++[0]) (.statement second::tail) first ++ statement (path++[1]) tail second
  | .ite prep condition yes no =>
    statement (path++[0]) (.branch condition yes no::tail) prep ++
    [⟨path++[1],.branch condition yes no,tail⟩] ++
    statement (path++[2]) tail yes ++ statement (path++[3]) tail no
  | .while prep condition ann body =>
    [⟨path++[0],.loopHead prep condition ann body,tail⟩] ++
    statement (path++[1]) (.loopTest prep condition ann body::tail) prep ++
    [⟨path++[2],.loopTest prep condition ann body,tail⟩] ++
    statement (path++[3]) (.loopNext prep condition ann body::tail) body ++
    [⟨path++[4],.loopNext prep condition ann body,tail⟩,
     ⟨path++[5],.loopBreak ann,tail⟩]
  | _ => []
termination_by structural stmt

def function (fn : Function) : List Node :=
  statement [] [] fn.body ++ [⟨[],.endFunction,[]⟩]

theorem Node.head_matches (node : Node) (todo : List Task) (h : node.matches todo) :
    node.source.matches todo := by
  rcases node with ⟨path, source, tail⟩
  cases source <;> cases todo with
  | nil => simp_all [Node.matches, ControlPoint.matches]
  | cons task rest =>
    cases task <;> simp_all [Node.matches, ControlPoint.matches, point]

/-- The current structural path and its entire pending task stack agree. -/
def Current (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) : Prop :=
  ∃ fn, p.function ir.frame.function = .ok fn ∧
    ∃ source ∈ function fn, ∃ node ∈ image.nodes,
      node.function = ir.frame.function ∧ node.path = source.path ∧
      node.source = source.source ∧ source.matches ir.todo ∧
      s.machine.pc = a.imageBase+BitVec.ofNat 64 node.code.startByte

theorem Current.head (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) (h : Current p image a ir s) :
    ∃ node ∈ image.nodes, node.function = ir.frame.function ∧ node.source.matches ir.todo ∧
      s.machine.pc = a.imageBase+BitVec.ofNat 64 node.code.startByte := by
  obtain ⟨fn, _, source, _, node, hn, hf, _, hs, hm, hp⟩ := h
  exact ⟨node,hn,hf,hs.symm ▸ source.head_matches ir.todo hm,hp⟩

/-- A suspended caller is tied to a specific structural call, destinations,
and full saved IR tail. The next recursive frame is that caller's caller. -/
def Suspended (p : Program) (image : Image) : Name → List Caller → Prop
  | _, [] => True
  | callee, caller::rest => ∃ fn, p.function caller.frame.function = .ok fn ∧
    ∃ source ∈ function fn, ∃ destinations args location,
      source.source = .statement (.call destinations callee args location) ∧
      caller.destinations = destinations ∧ caller.rest.map point = source.tail ∧
      (∃ site ∈ image.calls, site.caller = caller.frame.function ∧ site.callee = callee ∧
        site.path = source.path ∧ site.continuation = source.tail.headD .endFunction) ∧
      Suspended p image caller.frame.function rest

/-- Canonical full-home bits are stronger than Ty.read, which accepts any
nonzero byte as true and ignores high bytes of a narrow scalar home. -/
def CanonicalBindings (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (frame : Frame) (layout : FunctionFrame) (active : Bool) : Prop :=
  ∀ binding ∈ frame.bindings, ∃ home ∈ layout.homes,
    home.name = binding.decl.name ∧ home.ty = binding.decl.ty ∧
    ∀ value, ir.state.cells binding.cell = some value →
      let slot := homeAddress a layout home
      let target := if home.indirect then s.machine.mem.readLE slot 8 else slot
      if active && home.register.isSome && !home.indirect then
        s.machine.x (home.register.getD 0) = valueBits value
      else s.machine.mem.readLE target 8 = valueBits value

/-- Source frame shape is a runtime invariant, not a consequence of validating
an unrelated Program or of the one-directional original BindingRel. -/
def FrameShape (p : Program) (frame : Frame) : Prop :=
  ∃ fn, p.function frame.function = .ok fn ∧
    frame.bindings.map (·.decl) = fn.locals ∧ frame.results = fn.results ∧
    (frame.bindings.map (·.cell)).Nodup ∧ (frame.buffers.map (·.name)).Nodup ∧
    (∀ spec, Param.buffer spec ∈ fn.params → ∃ buffer ∈ frame.buffers,
      buffer.name = spec.name ∧ buffer.layout = spec.layout ∧ buffer.writable = spec.writable)

end ControlContext

/-- Proposed local premise for actual source-to-word composition. No stronger
claim is silently attached to the frozen StateRel or to the static certificate.
This records additional obligations, not a replacement for the separate
DescriptorRel repair proved necessary in DescriptorObstruction. -/
structure StructuredStateRel (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) : Prop extends StateRel p image a ir s where
  completeControl : ControlContext.Current p image a ir s
  suspendedControl : ControlContext.Suspended p image ir.frame.function ir.callers
  frameShape : ControlContext.FrameShape p ir.frame ∧
    ∀ caller ∈ ir.callers, ControlContext.FrameShape p caller.frame
  canonicalCurrent : ∃ layout ∈ image.allocation.frames, layout.function = ir.frame.function ∧
    ControlContext.CanonicalBindings a ir s ir.frame layout true
  canonicalCallers : ∀ caller ∈ ir.callers, ∃ layout ∈ image.allocation.frames,
    layout.function = caller.frame.function ∧ ControlContext.CanonicalBindings a ir s caller.frame layout false

#print axioms ControlContext.Node.head_matches
#print axioms ControlContext.Current.head
end Validator.Lower.FragmentV1
