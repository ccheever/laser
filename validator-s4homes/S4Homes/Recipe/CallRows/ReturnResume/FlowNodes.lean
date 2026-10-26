import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.ReturnResume.JumpRoute

/-!
[observed] Port of S3 return-resumption control proof over configured executable syntax.
-- @ref LLP 0002.003#118-s4-the-route — retain exact continuation routes after widening homes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
open R3
open Showcase.FragmentV1 FragmentV1Alloc Validator.Lower.FragmentV1.Recipe
open Encode (Item Label)
open Simulation.Frames (lookup_function registerCode)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
theorem resolved_node_start (labels : Labels) (source : SymbolicNode) (node : NodeBoundary)
    (run : resolveNode labels source = .ok node) :
    labelOffset labels source.startLabel = .ok node.code.startByte := by
  unfold resolveNode at run
  obtain ⟨start, startAt, h1⟩ := except_bind_ok run
  obtain ⟨finish, _, h2⟩ := except_bind_ok h1
  obtain ⟨returned, _, h3⟩ := except_bind_ok h2
  obtain ⟨broken, _, h4⟩ := except_bind_ok h3
  obtain ⟨continued, _, h5⟩ := except_bind_ok h4
  split at h5
  · cases h5
  · cases h5
    exact startAt

theorem image_node_at {p : Program} {image : Image} (spec : SyntaxImage p image)
    (source : SymbolicNode) (member : source ∈ spec.symbolic.nodes) (byte : Nat)
    (label : spec.labels[source.startLabel]? = some byte) :
    ∃ node ∈ image.nodes, node.function = source.function ∧ node.path = source.path ∧
      node.source = source.source ∧ node.code.startByte = byte := by
  obtain ⟨node, nodeMember, run⟩ := mapM_result (resolveNode spec.labels) spec.symbolic.nodes image.nodes
    spec.nodes source member
  have fields := resolved_node_metadata spec.labels source node run
  have start := resolved_node_start spec.labels source node run
  have selected : labelOffset spec.labels source.startLabel = .ok byte := by
    change requireSome (spec.labels[source.startLabel]?) _ = _
    rw [label]
    rfl
  exact ⟨node, nodeMember, fields.1, fields.2.1, fields.2.2, Except.ok.inj (start.symm.trans selected)⟩

theorem FlowSlice.rootNode {p : Program} {image : Image} {spec : SyntaxImage p image}
    (ctx : Context) (path : List Nat) (exits : Exits) (continuation : ControlPoint) (stmt : Stmt)
    (slice : FlowSlice spec (S4Homes.recipeStatement ctx path exits continuation stmt)) :
    ∃ node ∈ image.nodes, node.function = ctx.fn.name ∧ node.path = path ∧
      node.source = .statement stmt ∧ node.code.startByte = slice.start := by
  let slice := slice.castAction (S4Homes.recipeStatement.eq_def ctx path exits continuation stmt)
  obtain ⟨start, s1, s1Start, s1End⟩ := slice.freshBind
  obtain ⟨finish, s2, s2Start, s2End⟩ := s1.freshBind
  obtain ⟨marked, s3, markedStart, adjacent, s3End⟩ := s2.split (by
    intro _
    cases stmt
    all_goals dsimp only
    all_goals repeat' first
      | exact tail_pure _
      | exact tail_emit _
      | exact tail_lift _
      | exact tail_error _
      | exact tail_expression _ _ _
      | exact tail_slot _ _ _ _
      | exact tail_call _ _ _ _ _ _
      | exact tail_writeHome _ _ _ _
      | exact tail_fieldAddress _ _ _ _
      | exact tail_memoryAt _ _ _ _ _
      | exact tail_freshLabel
      | exact tail_addNode _ _ _ _ _ _
      | exact tail_statement _ _ _ _ _
      | refine tail_forIn _ _ _ (fun _ _ => ?_)
      | refine tail_bind _ _ ?_ (fun _ => ?_)
      | apply tail_if
      | (dsimp only; split))
  obtain ⟨added, s4, addedStart, adjacent2, s4End⟩ := s3.split (by
    intro _
    cases stmt
    all_goals dsimp only
    all_goals repeat' first
      | exact tail_pure _
      | exact tail_emit _
      | exact tail_lift _
      | exact tail_error _
      | exact tail_expression _ _ _
      | exact tail_slot _ _ _ _
      | exact tail_call _ _ _ _ _ _
      | exact tail_writeHome _ _ _ _
      | exact tail_fieldAddress _ _ _ _
      | exact tail_memoryAt _ _ _ _ _
      | exact tail_freshLabel
      | exact tail_addNode _ _ _ _ _ _
      | exact tail_statement _ _ _ _ _
      | refine tail_forIn _ _ _ (fun _ _ => ?_)
      | refine tail_bind _ _ ?_ (fun _ => ?_)
      | apply tail_if
      | (dsimp only; split))
  have markFacts := marked.mark start
  have nodeFacts := added.addNode ctx path (.statement stmt) start finish exits
  have atStart : spec.labels[start]? = some slice.start := by
    simpa only [markedStart, s2Start, s1Start] using markFacts.1
  exact image_node_at spec _ nodeFacts.1 slice.start atStart

theorem statement_root_member (stmt : Stmt) (path : List Nat) (tail : List ControlPoint) :
    (⟨path, .statement stmt, tail⟩ : ControlContext.Node) ∈ ControlContext.statement path tail stmt := by
  cases stmt <;> simp [ControlContext.statement]

theorem FlowTarget.statement_start {p : Program} {image : Image} {spec : SyntaxImage p image}
    (ctx : Context) (path : List Nat) (tail : List ControlPoint) (exits : Exits)
    (continuation : ControlPoint) (stmt : Stmt)
    (member : (⟨path, .statement stmt, tail⟩ : ControlContext.Node) ∈ ControlContext.function ctx.fn)
    (slice : FlowSlice spec (S4Homes.recipeStatement ctx path exits continuation stmt)) :
    FlowTarget p image ctx.fn (.statement stmt :: tail) slice.start := by
  obtain ⟨node, nodeMember, function, pathEq, point, start⟩ := slice.rootNode ctx path exits continuation stmt
  exact ⟨⟨path, .statement stmt, tail⟩, member, node, nodeMember, function, pathEq, point, rfl,
    start.symm ▸ JumpRoute.refl slice.start⟩

#print axioms FlowSlice.rootNode

end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
