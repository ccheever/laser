import S4Homes.Recipe.QRet.RowNodes
import S4Homes.Recipe.QRet.RowExtraction

/-!
[observed] S3 function/global structural-key projection for configured
functions, then reuse S3's source-tree key uniqueness theorem.
-- @ref LLP 0002.003#118-s4-the-route — resolve configured loop nodes uniquely by source identity.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.RowSyntax
open Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements (bind_ok function_lookup validated_functionNames functionList_keys_nodup)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

attribute [local irreducible] recipeExpression recipeStatement

theorem nodes_ingress (ctx : Context) : NoNodes (ingress ctx) := by
  unfold ingress
  repeat' (first
    | exact nodes_pure _
    | exact nodes_lift _
    | exact nodes_slot _ _ _ _
    | exact nodes_memoryAt _ _ _ _ _
    | exact nodes_constant _ _
    | exact nodes_emit _
    | (refine nodes_bind _ _ ?_ (fun value => ?_))
    | (refine nodes_forIn _ _ _ (fun value acc => ?_))
    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']))

theorem nodes_parameterRegister (frame : FunctionFrame) (param : Param) : NoNodes
    (match param with
    | .value name => do
      let h ← liftM (home frame name)
      if let some reg := h.register then
        memoryAt true (← if atomicWide.wideHomes then pure .x else sizeOf h.ty) (homeRegister reg) 6 (frame.offset+h.offset)
      pure (ForInStep.yield PUnit.unit)
    | _ => pure (ForInStep.yield PUnit.unit)) := by
  cases param
  all_goals (repeat' (first
    | exact nodes_pure _
    | exact nodes_lift _
    | exact nodes_memoryAt _ _ _ _ _
    | (refine nodes_bind _ _ ?_ (fun value => ?_))
    | split))

theorem nodes_initializeLocals (fn : Function) (frame : FunctionFrame) : NoNodes
    (forIn frame.homes PUnit.unit fun home _ => do
      let parameter := fn.params.any fun param => match param with
        | .value name => name == home.name
        | .inout names => names.contains home.name
        | .buffer _ => false
      if !parameter then slot false 0 frame home.offset
      pure (ForInStep.yield PUnit.unit)) := by
  apply nodes_forIn
  intro home acc
  dsimp only
  split
  · exact nodes_bind _ _ (nodes_slot _ _ _ _) (fun _ => nodes_pure _)
  · exact nodes_pure _

theorem nodes_initializeParams (fn : Function) (frame : FunctionFrame) : NoNodes
    (forIn fn.params PUnit.unit fun param _ => match param with
    | .value name => do
      let h ← liftM (home frame name)
      if let some reg := h.register then
        memoryAt true (← if atomicWide.wideHomes then pure .x else sizeOf h.ty) (homeRegister reg) 6 (frame.offset+h.offset)
      pure (ForInStep.yield PUnit.unit)
    | _ => pure (ForInStep.yield PUnit.unit)) := by
  apply nodes_forIn
  intro param acc
  exact nodes_parameterRegister _ _

attribute [local irreducible] NodeCode NoNodes

theorem function_nodeKeys (p : Program) (allocation : AllocationCandidate) (fn : Function) :
    NodeCode (recipeFunction atomicWide p allocation fn)
      (statementKeys fn.name [] fn.body ++ [(fn.name, [], .endFunction)]) := by
  unfold recipeFunction
  simp only [atomicWide, literalWide, nozeroWide, Bool.not_true, Bool.false_eq_true, ite_false]
  repeat' (first
    | (refine nodeCode_cons _ _ _ _ ?_ ?_
       · exact nodeCode_addNode _ _ _ _ _ _)
    | (refine nodeCode_prefix _ _ _ ?_ ?_
       · first
          | exact nodes_pure _
          | exact nodes_lift _
          | exact nodes_emit _
          | exact nodes_slot _ _ _ _
          | exact nodes_memoryAt _ _ _ _ _
          | exact nodes_constant _ _
          | exact nodes_ingress _
          | exact nodes_initializeLocals _ _
          | exact nodes_initializeParams _ _)
    | (refine nodeCode_bind _ _ _ _ ?_ ?_
       · exact statement_nodeKeys _ _ _ _ _)
    | apply nodeCode_if
    | apply nodeCode_of_noNodes
    | exact nodes_pure _
    | exact nodes_lift _
    | exact nodes_emit _
    | exact nodes_slot _ _ _ _
    | exact nodes_memoryAt _ _ _ _ _
    | exact nodes_constant _ _
    | exact nodes_ingress _
    | exact nodes_parameterRegister _ _
    | (refine nodes_bind _ _ ?_ (fun value => ?_))
    | (refine nodes_forIn _ _ _ (fun value acc => ?_))
    | apply nodes_if
    | (intro value)
    | (dsimp only; split)
    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
    | (intro input value output h; cases h <;> rfl))

theorem resolveNode_key {labels : Labels} {symbolic : SymbolicNode} {node : NodeBoundary}
    (h : resolveNode labels symbolic = .ok node) : resolvedKey node = nodeKey symbolic := by
  unfold resolveNode at h
  repeat (rw [bind_ok] at h; obtain ⟨_, _, h⟩ := h)
  split at h
  · cases h
  · cases h; rfl

theorem resolveNode_start {labels : Labels} {symbolic : SymbolicNode} {node : NodeBoundary}
    (h : resolveNode labels symbolic = .ok node) :
    labels.get? symbolic.startLabel = some node.code.startByte := by
  unfold resolveNode at h
  obtain ⟨start, hs, h⟩ := (bind_ok _ _ _).mp h
  have lookup : labels.get? symbolic.startLabel = some start := by
    unfold labelOffset at hs
    cases hv : labels.get? symbolic.startLabel with
    | none => rw [hv] at hs; cases hs
    | some actual =>
      rw [hv] at hs
      have same : actual = start := Except.ok.inj hs
      rw [same]
  repeat (rw [bind_ok] at h; obtain ⟨_, _, h⟩ := h)
  split at h
  · cases h
  · cases h; exact lookup

theorem mapM_preserves_keys {α β κ ε : Type} (f : α → Except ε β) (firstKey : α → κ) (secondKey : β → κ)
    (preserved : ∀ x y, f x = .ok y → secondKey y = firstKey x)
    {xs : List α} {ys : List β} (h : xs.mapM f = .ok ys) : ys.map secondKey = xs.map firstKey := by
  induction xs generalizing ys with
  | nil => cases h; rfl
  | cons x xs ih =>
    rw [List.mapM_cons] at h
    obtain ⟨y, hy, h⟩ := (bind_ok _ _ _).mp h
    obtain ⟨rest, hr, h⟩ := (bind_ok _ _ _).mp h
    cases h
    simp only [List.map_cons, preserved x y hy, ih hr]

theorem mapM_member {α β ε : Type} (f : α → Except ε β) {xs : List α} {ys : List β}
    {value : β} (mapping : xs.mapM f = .ok ys) (member : value ∈ ys) :
    ∃ source ∈ xs, f source = .ok value := by
  induction xs generalizing ys with
  | nil => cases mapping; simp at member
  | cons first rest ih =>
    rw [List.mapM_cons] at mapping
    obtain ⟨head, hh, mapping⟩ := (bind_ok _ _ _).mp mapping
    obtain ⟨tail, ht, mapping⟩ := (bind_ok _ _ _).mp mapping
    cases mapping
    rcases List.mem_cons.mp member with rfl | member
    · exact ⟨first, by simp, hh⟩
    · obtain ⟨source, hs, hr⟩ := ih ht member
      exact ⟨source, by simp [hs], hr⟩

theorem mapM_source {α β ε : Type} (f : α → Except ε β) {xs : List α} {ys : List β}
    {source : α} (mapping : xs.mapM f = .ok ys) (member : source ∈ xs) :
    ∃ value ∈ ys, f source = .ok value := by
  induction xs generalizing ys with
  | nil => simp at member
  | cons first rest ih =>
    rw [List.mapM_cons] at mapping
    obtain ⟨head, hh, mapping⟩ := (bind_ok _ _ _).mp mapping
    obtain ⟨tail, ht, mapping⟩ := (bind_ok _ _ _).mp mapping
    cases mapping
    rcases List.mem_cons.mp member with rfl | member
    · exact ⟨head, by simp, hh⟩
    · obtain ⟨value, hv, hr⟩ := ih ht member
      exact ⟨value, by simp [hv], hr⟩

theorem lowerFunctions_nodeKeys {p : Program} {allocation : AllocationCandidate}
    {functions : List Function} {fresh : Nat} {whole : BuildState}
    (h : recipeFunctions atomicWide p allocation functions fresh = .ok whole) :
    whole.nodes.map nodeKey = functions.flatMap functionKeys := by
  induction functions generalizing fresh whole with
  | nil => cases h; rfl
  | cons fn functions ih =>
    cases hh : recipeFunctionState atomicWide p allocation fn fresh with
    | error e => simp [recipeFunctions, hh, bind, Except.bind] at h
    | ok head =>
      cases ht : recipeFunctions atomicWide p allocation functions head.fresh with
      | error e => simp [recipeFunctions, hh, ht, bind, Except.bind] at h
      | ok tail =>
        have he : appendFunction head tail = whole := by
          simpa only [recipeFunctions, hh, ht, bind, Except.bind, pure, Except.pure, Except.ok.injEq] using h
        subst whole
        have projected := function_nodeKeys p allocation fn
        unfold NodeCode at projected
        have key := projected {fresh} () head (function_run hh)
        simp only [List.map_nil, List.append_nil] at key
        simp only [appendFunction, List.map_append, List.map_reverse, key, List.reverse_reverse,
          List.flatMap_cons, functionKeys, Simulation.Statements.functionKeys, statementKeys, ih ht]

theorem static_nodeKeys {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : QRet.Static p candidate image) :
    ∃ root, p.function p.entry.function = .ok root ∧
      image.nodes.map resolvedKey =
        (root :: p.functions.filter (fun fn => fn.name != p.entry.function)).flatMap functionKeys := by
  obtain ⟨stream, hs⟩ := static_stream h
  have resolved := mapM_preserves_keys (resolveNode stream.labels) nodeKey resolvedKey
    (fun _ _ hr => resolveNode_key hr) stream.nodes
  cases rootLookup : p.function p.entry.function with
  | error e => simp [recipeProgram, fromIR, rootLookup, Except.mapError, bind, Except.bind] at hs
  | ok root =>
    have lowered : recipeFunctions atomicWide p image.allocation
        (root::p.functions.filter (fun fn => fn.name != p.entry.function)) 0 = .ok stream.symbolic := by
      simpa only [recipeProgram, fromIR, rootLookup, Except.mapError, bind, Except.bind] using hs
    exact ⟨root, rfl, resolved.trans (lowerFunctions_nodeKeys lowered)⟩

theorem node_has_symbolic_start {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : QRet.Static p candidate image) {node : NodeBoundary} (member : node ∈ image.nodes) :
    ∃ stream : Stream image, ∃ symbolic ∈ stream.symbolic.nodes,
      resolveNode stream.labels symbolic = .ok node ∧
      stream.labels.get? symbolic.startLabel = some node.code.startByte ∧
      resolvedKey node = nodeKey symbolic := by
  obtain ⟨stream, _⟩ := static_stream h
  obtain ⟨symbolic, hm, hr⟩ := mapM_member (resolveNode stream.labels) stream.nodes member
  exact ⟨stream, symbolic, hm, hr, resolveNode_start hr, resolveNode_key hr⟩

theorem static_nodeKeys_nodup {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : QRet.Static p candidate image) : (image.nodes.map resolvedKey).Nodup := by
  obtain ⟨root, lookup, keys⟩ := static_nodeKeys h
  rw [keys]
  apply functionList_keys_nodup
  have original : p.functions.Pairwise (fun first second => first.name ≠ second.name) := by
    simpa only [List.Nodup, List.pairwise_map] using validated_functionNames h.valid
  apply List.pairwise_cons.mpr
  refine ⟨?_, original.filter _⟩
  intro fn member
  have different := (List.mem_filter.mp member).2
  have rootName := (function_lookup lookup).2
  intro same
  have bad : fn.name = p.entry.function := same.symm.trans rootName
  simp [bad] at different

theorem node_unique {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : QRet.Static p candidate image) {first second : NodeBoundary}
    (hf : first ∈ image.nodes) (hs : second ∈ image.nodes)
    (key : resolvedKey first = resolvedKey second) : first = second := by
  have injective := List.pairwise_map.mp (static_nodeKeys_nodup h)
  let R : NodeBoundary → NodeBoundary → Prop := fun a b => resolvedKey a = resolvedKey b → a = b
  have forward : image.nodes.Pairwise R := injective.imp (fun different same => False.elim (different same))
  have backward : image.nodes.Pairwise (flip R) := forward.imp (fun equal same => (equal same.symm).symm)
  exact List.Pairwise.forall_of_forall_of_flip (fun node _ _ => rfl) forward backward hf hs key


#print axioms node_unique
end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.RowSyntax
