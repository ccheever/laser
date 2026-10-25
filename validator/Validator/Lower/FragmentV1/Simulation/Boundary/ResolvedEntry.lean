import Validator.Lower.FragmentV1.Simulation.Boundary.FunctionSyntax
import Validator.Lower.FragmentV1.Simulation.Boundary.Labels

/-!
[inferred] Transport the emitted root label through independent label
collection and node resolution. The resulting PC offset is the byte length of
the actual preparation code, not an assumed body-entry address.
-- @ref LLP 0002.003#34-producers — bind source entry control to resolved image metadata.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 Certificate
set_option Elab.async false

private theorem label_zero : "L"++toString (0 : Nat) = "L0" := by decide +kernel
private theorem label_one : "L"++toString (1 : Nat) = "L1" := by decide +kernel

def rootNode (ctx : Context) : SymbolicNode :=
  ⟨ctx.fn.name,[],.statement ctx.fn.body,"L0","L1",returnLabel ctx.fn.name,
    returnLabel ctx.fn.name,returnLabel ctx.fn.name⟩

theorem prepared_root_parts (ctx : Context) (code : List Arm64.Instr) (output : BuildState)
    (h : Extends (markedStatement ctx [] (rootExits ctx.fn.name) ctx.fn.body
      {items := code.reverse.map Item.instruction ++ [.label (functionLabel ctx.fn.name)]}) output) :
    (∃ rest, output.items.reverse = [.label (functionLabel ctx.fn.name)] ++
      code.map Item.instruction ++ .label "L0" :: rest) ∧ rootNode ctx ∈ output.nodes := by
  constructor
  · obtain ⟨items,he⟩ := h.items
    refine ⟨items.reverse, ?_⟩
    rw [← he]
    simp only [markedStatement, List.reverse_append, List.reverse_cons, ← List.map_reverse,
      List.reverse_reverse, List.reverse_singleton, List.reverse_nil, List.nil_append,
      List.append_assoc, label_zero]
    rfl
  · obtain ⟨nodes,he⟩ := h.nodes
    rw [← he]
    exact List.mem_append_right nodes (by simp only [markedStatement,rootNode,rootExits,label_zero,label_one,List.mem_cons,List.not_mem_nil,or_false]; rfl)

theorem mapM_source_member {α β ε : Type} (f : α → Except ε β) (xs : List α) (ys : List β)
    (h : xs.mapM f = .ok ys) (x : α) (hx : x ∈ xs) :
    ∃ y ∈ ys, f x = .ok y := by
  induction xs generalizing ys with
  | nil => simp at hx
  | cons a xs ih =>
    cases ha : f a with
    | error e => simp [ha,bind,Except.bind] at h
    | ok value =>
      cases ht : xs.mapM f with
      | error e => simp [ha,ht,bind,Except.bind] at h
      | ok values =>
        have he : value::values = ys := by simpa [ha,ht,bind,Except.bind,pure,Except.pure] using h
        subst ys
        rcases List.mem_cons.mp hx with rfl | hx
        · exact ⟨value,by simp,ha⟩
        · obtain ⟨y,hy,hf⟩ := ih values ht hx
          exact ⟨y,by simp [hy],hf⟩

theorem resolveNode_properties (labels : Labels) (source : SymbolicNode) (node : NodeBoundary)
    (h : resolveNode labels source = .ok node) :
    node.function = source.function ∧ node.path = source.path ∧ node.source = source.source ∧
      ∃ start, labelOffset labels source.startLabel = .ok start ∧ node.code.startByte = start := by
  unfold resolveNode at h
  cases hs : labelOffset labels source.startLabel with
  | error e => simp [hs,bind,Except.bind] at h
  | ok start =>
    simp only [hs,bind,Except.bind] at h
    repeat' (split at h <;> try { simp only [bind,Except.bind,pure,Except.pure] at h } <;> try { contradiction })
    all_goals
      have he := Except.ok.inj h
      subst node
      exact ⟨rfl,rfl,rfl,start,rfl,rfl⟩

theorem resolved_entry_prefix (ctx : Context) (symbolic : BuildState) (spec : Resolved)
    (pools : List FragmentV1Machine.PoolOffset) (code : List Arm64.Instr)
    (hresolve : resolve pools symbolic = .ok spec)
    (hitems : ∃ rest, symbolic.items = [.label (functionLabel ctx.fn.name)] ++
      code.map Item.instruction ++ .label "L0" :: rest)
    (hnode : rootNode ctx ∈ symbolic.nodes) :
    ∃ rest node, spec.instructions = code++rest ∧ node ∈ spec.nodes ∧
      node.function = ctx.fn.name ∧ node.path = [] ∧ node.source = .statement ctx.fn.body ∧
      node.code.startByte = 4*code.length := by
  obtain ⟨rest,hitems⟩ := hitems
  obtain ⟨labels,finish,all,hg,_,hi,hn,_⟩ := resolve_parts pools symbolic spec hresolve
  have hlabel : labelOffset labels "L0" = .ok (4*code.length) := by
    rw [hitems] at hg
    have hl := gather_label_offset ([.label (functionLabel ctx.fn.name)] ++ code.map Item.instruction)
      rest 0 {} labels "L0" finish Std.TreeMap.Raw.WF.empty hg
    simpa only [List.singleton_append,itemBytes,itemBytes_instructionItems,Nat.zero_add] using hl
  rw [hitems] at hi
  simp only [List.singleton_append, resolveItems, resolveItem, bind, Except.bind] at hi
  obtain ⟨instructions,_,hprefix⟩ := resolve_instruction_prefix labels all code (.label "L0"::rest) 0 _ hi
  obtain ⟨node,hm,hr⟩ := mapM_source_member _ _ _ hn _ hnode
  obtain ⟨hf,hpath,hsource,start,hs,hstart⟩ := resolveNode_properties labels (rootNode ctx) node hr
  have he : start = 4*code.length := Except.ok.inj (hs.symm.trans hlabel)
  exact ⟨instructions,node,hprefix,hm,hf,hpath,hsource,hstart.trans he⟩

#print axioms prepared_root_parts
#print axioms resolved_entry_prefix
end Validator.Lower.FragmentV1.Simulation.Boundary
