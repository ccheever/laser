import Validator.Lower.FragmentV1.Simulation.Statements.Substatements
import Validator.Lower.FragmentV1.Simulation.Statements.NodeUniqueness

/-!
[inferred] Structural source occurrences retain their whole pending tail.
Subtree membership and unique source keys justify entry into a sequence's
first child without admitting an arbitrary continuation.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve the complete pending task stack across administrative steps.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem StmtAt.subtree {route : List Nat} {part whole : Stmt} (h : StmtAt route part whole)
    (path : List Nat) (tail : List ControlPoint) :
    ∃ innerTail, ∀ node ∈ ControlContext.statement (path++route) innerTail part,
      node ∈ ControlContext.statement path tail whole := by
  induction h generalizing path tail with
  | root => exact ⟨tail, by simpa only [List.append_nil] using (fun node member => member)⟩
  | seqFirst h second ih =>
    obtain ⟨innerTail, includes⟩ := ih (path++[0]) (.statement second::tail)
    refine ⟨innerTail, ?_⟩
    intro node member
    have child := includes node (by simpa only [List.append_assoc] using member)
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, child, or_true, true_or]
  | seqSecond first h ih =>
    obtain ⟨innerTail, includes⟩ := ih (path++[1]) (tail)
    refine ⟨innerTail, ?_⟩
    intro node member
    have child := includes node (by simpa only [List.append_assoc] using member)
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, child, or_true]
  | itePrep h condition yes no ih =>
    obtain ⟨innerTail, includes⟩ := ih (path++[0]) (.branch condition yes no::tail)
    refine ⟨innerTail, ?_⟩
    intro node member
    have child := includes node (by simpa only [List.append_assoc] using member)
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, child, or_true, true_or]
  | iteYes prep condition h no ih =>
    obtain ⟨innerTail, includes⟩ := ih (path++[2]) (tail)
    refine ⟨innerTail, ?_⟩
    intro node member
    have child := includes node (by simpa only [List.append_assoc] using member)
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, child, or_true, true_or]
  | iteNo prep condition yes h ih =>
    obtain ⟨innerTail, includes⟩ := ih (path++[3]) (tail)
    refine ⟨innerTail, ?_⟩
    intro node member
    have child := includes node (by simpa only [List.append_assoc] using member)
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, child, or_true]
  | @loopPrep route part prep h condition ann body ih =>
    obtain ⟨innerTail, includes⟩ := ih (path++[1]) (.loopTest prep condition ann body::tail)
    refine ⟨innerTail, ?_⟩
    intro node member
    have child := includes node (by simpa only [List.append_assoc] using member)
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, child, or_true, true_or]
  | @loopBody route part body prep condition ann h ih =>
    obtain ⟨innerTail, includes⟩ := ih (path++[3]) (.loopNext prep condition ann body::tail)
    refine ⟨innerTail, ?_⟩
    intro node member
    have child := includes node (by simpa only [List.append_assoc] using member)
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, child, or_true, true_or]

private theorem root_at {path : List Nat} {tail : List ControlPoint} {stmt part : Stmt}
    {node : ControlContext.Node} (root : node = ⟨path, .statement stmt, tail⟩)
    (source : node.source = .statement part) :
    ∃ route, StmtAt route part stmt ∧ node.path = path++route := by
  subst node
  have same : stmt = part := ControlPoint.statement.inj source
  subst part
  exact ⟨[], .root stmt, by simp⟩

theorem statement_at_node {stmt : Stmt} {path : List Nat} {tail : List ControlPoint}
    {node : ControlContext.Node} {part : Stmt}
    (member : node ∈ ControlContext.statement path tail stmt) (source : node.source = .statement part) :
    ∃ route, StmtAt route part stmt ∧ node.path = path++route := by
  induction stmt generalizing path tail with
  | seq first second ihFirst ihSecond =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append] at member
    rcases member with root | left | right
    · exact root_at root source
    · obtain ⟨route, atPath, he⟩ := ihFirst left
      exact ⟨[0]++route, .seqFirst atPath second, by simpa only [List.append_assoc] using he⟩
    · obtain ⟨route, atPath, he⟩ := ihSecond right
      exact ⟨[1]++route, .seqSecond first atPath, by simpa only [List.append_assoc] using he⟩
  | ite prep condition yes no ihPrep ihYes ihNo =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, List.not_mem_nil, or_false, or_assoc] at member
    rcases member with root | prepared | tested | chosenYes | chosenNo
    · exact root_at root source
    · obtain ⟨route, atPath, he⟩ := ihPrep prepared
      exact ⟨[0]++route, .itePrep atPath condition yes no, by simpa only [List.append_assoc] using he⟩
    · subst node; cases source
    · obtain ⟨route, atPath, he⟩ := ihYes chosenYes
      exact ⟨[2]++route, .iteYes prep condition atPath no, by simpa only [List.append_assoc] using he⟩
    · obtain ⟨route, atPath, he⟩ := ihNo chosenNo
      exact ⟨[3]++route, .iteNo prep condition yes atPath, by simpa only [List.append_assoc] using he⟩
  | «while» prep condition annotation body ihPrep ihBody =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, List.not_mem_nil, or_false, or_assoc] at member
    rcases member with root | header | prepared | tested | bodyNode | next | broken
    · exact root_at root source
    · subst node; cases source
    · obtain ⟨route, atPath, he⟩ := ihPrep prepared
      exact ⟨[1]++route, .loopPrep atPath condition annotation body, by simpa only [List.append_assoc] using he⟩
    · subst node; cases source
    · obtain ⟨route, atPath, he⟩ := ihBody bodyNode
      exact ⟨[3]++route, .loopBody prep condition annotation atPath, by simpa only [List.append_assoc] using he⟩
    · subst node; cases source
    · subst node; cases source
  | skip | assign destination value | guard condition site code | fact fact
  | invariant clause | checkAccess buffer index fields write check
  | loadLane destination buffer offset check | storeLane buffer offset value check
  | load destination buffer index field check | store buffer index field value check
  | call destinations function args site | ret values | breakLoop | continueLoop =>
    all_goals simp only [ControlContext.statement, List.mem_cons, List.not_mem_nil, or_false] at member
    all_goals exact root_at member source

theorem function_at_node {fn : Function} {node : ControlContext.Node} {part : Stmt}
    (member : node ∈ ControlContext.function fn) (source : node.source = .statement part) :
    StmtAt node.path part fn.body := by
  rcases List.mem_append.mp member with statement | ending
  · obtain ⟨route, atPath, he⟩ := statement_at_node statement source
    have path : node.path = route := by simpa only [List.nil_append] using he
    simpa only [path] using atPath
  · have he : node = ⟨[], .endFunction, []⟩ := List.mem_singleton.mp ending
    subst node; cases source

def sourceKey (fn : Function) (node : ControlContext.Node) : NodeKey := (fn.name, node.path, node.source)

theorem source_keys_nodup (fn : Function) : ((ControlContext.function fn).map (sourceKey fn)).Nodup := by
  have keys : (ControlContext.function fn).map (sourceKey fn) = functionKeys fn := by
    rw [ControlContext.function, List.map_append]
    change ((ControlContext.statement [] [] fn.body).map (fun node => (fn.name, node.path, node.source))) ++
      [(fn.name, [], .endFunction)] = functionKeys fn
    rw [← statementKeys_control]
    rfl
  rw [keys]
  exact functionKeys_nodup fn

theorem source_node_unique (fn : Function) {first second : ControlContext.Node}
    (hf : first ∈ ControlContext.function fn) (hs : second ∈ ControlContext.function fn)
    (key : sourceKey fn first = sourceKey fn second) : first = second := by
  have injective := List.pairwise_map.mp (source_keys_nodup fn)
  let R : ControlContext.Node → ControlContext.Node → Prop := fun a b => sourceKey fn a = sourceKey fn b → a = b
  have forward : (ControlContext.function fn).Pairwise R := injective.imp (fun ne eq => False.elim (ne eq))
  have backward : (ControlContext.function fn).Pairwise (flip R) := forward.imp (fun eq same => (eq same.symm).symm)
  exact List.Pairwise.forall_of_forall_of_flip (fun node _ _ => rfl) forward backward hf hs key

theorem source_root_mem (path : List Nat) (tail : List ControlPoint) (stmt : Stmt) :
    (⟨path, .statement stmt, tail⟩ : ControlContext.Node) ∈ ControlContext.statement path tail stmt := by
  cases stmt <;> exact List.mem_cons_self

theorem source_subtree (fn : Function) (source : ControlContext.Node) (stmt : Stmt)
    (member : source ∈ ControlContext.function fn) (point : source.source = .statement stmt) :
    ∀ node ∈ ControlContext.statement source.path source.tail stmt, node ∈ ControlContext.function fn := by
  have atPath := function_at_node member point
  obtain ⟨innerTail, includes⟩ := atPath.subtree [] []
  have parent : (⟨source.path, .statement stmt, innerTail⟩ : ControlContext.Node) ∈ ControlContext.function fn := by
    apply List.mem_append_left
    apply includes
    exact source_root_mem _ _ _
  have same : (⟨source.path, .statement stmt, innerTail⟩ : ControlContext.Node) = source := by
    apply source_node_unique fn parent member
    simp only [sourceKey, point]
  have tail : innerTail = source.tail := congrArg ControlContext.Node.tail same
  intro node hn
  apply List.mem_append_left
  apply includes
  simpa only [List.nil_append, tail] using hn

theorem ite_source_child (fn : Function) (source : ControlContext.Node) (prep : Stmt)
    (condition : Expr) (yes no : Stmt) (member : source ∈ ControlContext.function fn)
    (point : source.source = .statement (.ite prep condition yes no)) :
    (⟨source.path++[0], .statement prep, .branch condition yes no::source.tail⟩ : ControlContext.Node) ∈
      ControlContext.function fn := by
  apply source_subtree fn source (.ite prep condition yes no) member point
  have prepared := source_root_mem (source.path++[0]) (.branch condition yes no::source.tail) prep
  simp only [ControlContext.statement, List.mem_cons, List.mem_append, prepared, true_or, or_true]

theorem while_source_head (fn : Function) (source : ControlContext.Node) (prep : Stmt)
    (condition : Expr) (ann : LoopAnn) (body : Stmt) (member : source ∈ ControlContext.function fn)
    (point : source.source = .statement (.while prep condition ann body)) :
    (⟨source.path++[0], .loopHead prep condition ann body, source.tail⟩ : ControlContext.Node) ∈
      ControlContext.function fn := by
  apply source_subtree fn source (.while prep condition ann body) member point
  simp [ControlContext.statement]

theorem seq_source_child (fn : Function) (source : ControlContext.Node) (first second : Stmt)
    (member : source ∈ ControlContext.function fn) (point : source.source = .statement (.seq first second)) :
    (⟨source.path++[0], .statement first, .statement second::source.tail⟩ : ControlContext.Node) ∈
      ControlContext.function fn := by
  have atPath := function_at_node member point
  obtain ⟨innerTail, includes⟩ := atPath.subtree [] []
  have parent : (⟨source.path, .statement (.seq first second), innerTail⟩ : ControlContext.Node) ∈
      ControlContext.function fn := by
    apply List.mem_append_left
    apply includes
    exact List.mem_cons_self
  have same : (⟨source.path, .statement (.seq first second), innerTail⟩ : ControlContext.Node) = source := by
    apply source_node_unique fn parent member
    simp only [sourceKey, point]
  have tail : innerTail = source.tail := congrArg ControlContext.Node.tail same
  apply List.mem_append_left
  apply includes
  rw [tail]
  apply List.mem_cons_of_mem
  apply List.mem_append_left
  exact source_root_mem _ _ _

#print axioms seq_source_child
end Validator.Lower.FragmentV1.Simulation.Statements
