import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.InoutLoop
import S4Homes.Recipe.CallRows.CallEntry.Value

/-!
[inferred] The machine's ordered pointer stores implement the source's
simultaneous bundle update. Name and cell identity come from successful
rootBindings and the complete prepared-frame declaration invariant.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — connect all forwarded fields to the actual prepared callee bindings.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Simulation.Frames
open Simulation.Frames.CallEntry (StableCell SourcePrepared PreparedBindings ReadyBinding DescriptorSlotsSame
  rootBindings_mapM rootBindings_names_eq binding_lookup_of_member liveSlotsSame_trans home_descriptor_ne validated_parameter_names)
set_option backward.isDefEq.respectTransparency false

theorem build_bind_ite {α β : Type} (condition : Prop) [Decidable condition]
    (yes no : Build α) (next : α → Build β) :
    (if condition then yes else no) >>= next =
      (if condition then yes >>= next else no >>= next) := by
  split <;> rfl

theorem argument_ty_beq (a b : Ty) : (a == b) = decide (a = b) := by
  cases a with
  | bool => cases b <;> rfl
  | lane128 => cases b <;> rfl
  | int w s k =>
    cases b with
    | bool => rfl
    | lane128 => rfl
    | int w' s' k' =>
      cases w <;> cases w' <;> cases s <;> cases s' <;> cases k <;> cases k' <;> rfl

theorem inout_factor (ctx : Context) (callee : FunctionFrame) (names actuals : List Name)
    (targets sources : List Binding)
    (targetNames : targets.map (·.decl.name) = names) (sourceNames : sources.map (·.decl.name) = actuals)
    (arity : targets.length = sources.length) :
    recipePrepareArgument ctx callee (.inout names) (.inout actuals) =
      (do pointerLoop ctx callee (targets.zip sources); pure ()) := by
  have lengths : names.length = actuals.length := by
    have left := congrArg List.length targetNames
    have right := congrArg List.length sourceNames
    simp only [List.length_map] at left right
    omega
  unfold recipePrepareArgument pointerLoop pointerArgument
  simp only [lengths, bne_self_eq_false, Bool.false_eq_true, ite_false]
  rw [← targetNames, ← sourceNames, List.zip_map]
  simp only [List.forIn_map, bind_assoc, build_bind_ite]
  rfl

theorem inout_prepared_impl (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : Context) (context : ContextAt p image ir ctx)
    (data : DataRel p image a ir s) (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (fn : Function) (lookup : p.function fn.name = .ok fn)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames) (function : callee.function = fn.name)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (before after : Prepared) (names actuals : List Name) (param : Param.inout names ∈ fn.params)
    (source : prepareArg ir.frame before (.inout names) (.inout actuals) = .ok after)
    (invariant : SourcePrepared fn ir.state.nextCell ir.frame ir.state before)
    (ready : PreparedBindings image a ir callee before s) (start finish : Nat)
    (window : Window whole (recipePrepareArgument ctx callee (.inout names) (.inout actuals)) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      PreparedBindings image a ir callee after t ∧ DescriptorSlotsSame a callee s t ∧
      LiveSlotsSame image a ir s t := by
  cases argumentTransfer ir.frame before after (.inout names) (.inout actuals) source with
  | inout _ _ targets sources first sourceRoot targetRoot arity head unreserved unshared unsupplied typed =>
    have targetNames := rootBindings_names_eq before.callee names targets targetRoot
    have sourceNames := rootBindings_names_eq ir.frame actuals sources sourceRoot
    have arity := arity.symm
    have uniqueNames : names.Nodup :=
      (List.pairwise_flatMap.mp (validated_parameter_names p fn static.valid (lookup_function lookup).1)).1
        (.inout names) param
    have pairNames : (targets.zip sources).map (fun pair => pair.1.decl.name) = names := by
      calc
        _ = ((targets.zip sources).map Prod.fst).map (fun binding : Binding => binding.decl.name) := by
          simp only [List.map_map, Function.comp_def]
        _ = targets.map (·.decl.name) := by rw [List.map_fst_zip (by omega)]
        _ = names := targetNames
    rw [inout_factor ctx callee names actuals targets sources targetNames sourceNames arity] at window
    obtain ⟨_, loopEnd, loopWindow, pureWindow⟩ := window_bind whole _ _ (tail_pointerLoop _ _ _)
      (fun _ => tail_pure ()) start finish window
    have finishEq := window_pure whole () loopEnd finish pureWindow
    rw [← finishEq] at loopWindow
    obtain ⟨t, segment, tData, tPC, claims, untouched, descriptors, live⟩ :=
      pointer_loop p candidate image static a ir s ctx context data whole labels all bytes gathered pools resolved
        fn (lookup_function lookup).1 callee member function fresh before.callee invariant.declarations invariant.names
        (targets.zip sources) (pairNames ▸ uniqueNames)
        (fun pair hm => rootBindings_member before.callee names targets targetRoot pair.1 (List.of_mem_zip hm).1)
        (fun pair hm => rootBindings_member ir.frame actuals sources sourceRoot pair.2 (List.of_mem_zip hm).2)
        (fun pair hm => by simpa only [argument_ty_beq, decide_eq_true_eq] using List.all_eq_true.mp typed pair hm)
        start finish loopWindow pc
    refine ⟨t, segment, tData, tPC, ?_, descriptors, live⟩
    intro binding bindingMember supplied
    change binding ∈ forwardBindings before.callee.bindings targets sources at bindingMember
    unfold forwardBindings at bindingMember
    obtain ⟨original, originalMember, rfl⟩ := List.mem_map.mp bindingMember
    cases selected : (targets.zip sources).find? (fun pair => pair.1.decl.name == original.decl.name) with
    | none =>
      have notInNames : original.decl.name ∉ names := by
        intro inNames
        have mapped : original.decl.name ∈ (targets.zip sources).map (fun pair => pair.1.decl.name) := pairNames ▸ inNames
        obtain ⟨pair, pairMember, pairName⟩ := List.mem_map.mp mapped
        have absent := List.find?_eq_none.mp selected pair pairMember
        simp only [pairName, beq_self_eq_true] at absent
        contradiction
      simp only [selected] at supplied ⊢
      have supplied : original.decl.name ∈ before.supplied :=
        (List.mem_append.mp supplied).resolve_left notInNames
      apply ReadyBinding.transport image a ir callee before.state before.state s t original
        (ready original originalMember supplied) rfl
      intro home hm name
      exact untouched home hm (by rw [name, pairNames]; exact notInNames)
    | some pair =>
      rcases pair with ⟨target, owner⟩
      have pairMember := List.mem_of_find?_eq_some selected
      have targetMember := rootBindings_member before.callee names targets targetRoot target (List.of_mem_zip pairMember).1
      have targetName : target.decl.name = original.decl.name := by simpa using List.find?_some selected
      have targetEq := key_injective (·.decl.name) before.callee.bindings invariant.names target original
        targetMember originalMember targetName
      obtain ⟨home, hm, name, ty, initialized, addr, stable, bits⟩ := claims (target, owner) pairMember
      have suppliedName : home.name ∈ names := by
        rw [name]
        exact rootBindings_names before.callee names targets targetRoot target (List.of_mem_zip pairMember).1
      have checked := (static.allocation.2.2.1 callee member).2.2.2.2.2.2.2.1 fn
        (lookup_function lookup).1 function.symm
      have indirect := (checked.2.2.1 home hm).1.trans (inoutFormal_mem fn names home.name param suppliedName)
      have homeName : home.name = original.decl.name :=
        name.trans (congrArg (fun b : Binding => b.decl.name) targetEq)
      have homeType : home.ty = original.decl.ty :=
        ty.trans (congrArg (fun b : Binding => b.decl.ty) targetEq)
      refine ⟨home, hm, homeName, homeType, initialized,
        home_scalar p candidate image static callee member home hm, ?_⟩
      simp only [indirect, ite_true]
      exact ⟨initialized, addr, stable, bits⟩

#print axioms inout_prepared_impl
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
