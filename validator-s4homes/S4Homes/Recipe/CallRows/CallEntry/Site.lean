import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.CallWindows

/-!
[inferred] Continuation metadata is emitted at the same zero-size label
immediately after BL. The window's metadata subset proves that this actual
site, with its full caller continuation, belongs to the certified image.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — tie saved LR to the actual suspended recipeCall site.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Frames (lookup_function valid_function_names key_injective)
set_option backward.isDefEq.respectTransparency false

theorem window_site (whole : BuildState) (site : SymbolicCall) (start finish : Nat)
    (window : Window whole (modify fun s => {s with calls := site :: s.calls} : Build Unit)
      start finish) : finish = start ∧ site ∈ whole.calls := by
  obtain ⟨fresh, value, output, before, after, run, items, hs, hf, _, calls⟩ := window
  have same : output = {fresh, calls := [site]} := by cases run; rfl
  refine ⟨?_, calls site ?_⟩
  · simpa only [same, List.reverse_nil, itemBytes, Nat.add_zero] using hf
  · simp only [same, List.mem_singleton]

theorem resumption_site (whole : BuildState) (image : Image) (labels : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (calls : whole.calls.mapM (resolveCall labels) = .ok image.calls)
    (ctx : Context) (path : List Nat) (continuation : ControlPoint)
    (callee : FunctionFrame) (destinations : List Name) (name : Name)
    (start finish : Nat)
    (window : Window whole (resumption ctx path continuation callee destinations name) start finish) :
    ∃ site ∈ image.calls, site.caller = ctx.fn.name ∧ site.callee = name ∧ site.path = path ∧
      site.returnByte = start ∧ site.continuation = continuation := by
  unfold resumption at window
  have afterLabel (label : Label) : Tail (do
      mark label
      modify fun s => {s with calls := ⟨ctx.fn.name, name, path, label, continuation⟩ :: s.calls}
      spill ctx.frame true
      copies ctx callee destinations) := by
    exact tail_bind _ _ (tail_emit _) (fun _ => tail_bind _ _ (tail_addCall _) (fun _ =>
      tail_bind _ _ (tail_spill _ _) (fun _ => tail_copies _ _ _)))
  obtain ⟨label, freshEnd, freshWindow, rest⟩ := window_bind whole freshLabel _ tail_freshLabel
    afterLabel start finish window
  have freshEndEq := window_zero_fresh whole start freshEnd freshWindow
  subst freshEnd
  obtain ⟨_, markEnd, markWindow, rest⟩ := window_bind whole (mark label) _ (tail_emit _)
    (fun _ => tail_bind _ _ (tail_addCall _) (fun _ =>
      tail_bind _ _ (tail_spill _ _) (fun _ => tail_copies _ _ _))) start finish rest
  obtain ⟨markEndEq, before, after, items, startAt⟩ := window_mark whole label start markEnd markWindow
  subst markEnd
  obtain ⟨_, metadataEnd, siteWindow, _⟩ := window_bind whole
    (modify fun s => {s with calls := ⟨ctx.fn.name, name, path, label, continuation⟩ :: s.calls} : Build Unit)
    _ (tail_addCall _) (fun _ => tail_bind _ _ (tail_spill _ _) (fun _ => tail_copies _ _ _))
    start finish rest
  have siteMember := (window_site whole _ start metadataEnd siteWindow).2
  have labelValue : labels[label]? = some start := by
    simpa only [← startAt] using gatherLabels_mark before after label labels bytes (items ▸ gathered)
  have offset : labelOffset labels label = .ok start := by
    simp only [labelOffset, requireSome, Std.TreeMap.Raw.get?_eq_getElem?, labelValue]
  obtain ⟨site, member, resolved⟩ := mapM_image calls
    ⟨ctx.fn.name, name, path, label, continuation⟩ siteMember
  have siteEq : site = ⟨ctx.fn.name, name, path, start, continuation⟩ := by
    simpa only [resolveCall, offset, bind, Except.bind, pure, Except.pure, Except.ok.injEq] using resolved.symm
  exact ⟨site, member, siteEq ▸ rfl, siteEq ▸ rfl, siteEq ▸ rfl, siteEq ▸ rfl, siteEq ▸ rfl⟩

theorem current_call_window (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (destinations : List Name) (name : Name) (args : List CallArg) (site : Site) (tail : List Task)
    (todo : ir.todo = .stmt (.call destinations name args site) :: tail) :
    ∃ whole labels bytes all ctx path start finish,
      recipeProgram atomicWide p image.allocation = .ok whole ∧
      gatherLabels whole.items 0 {} = .ok (labels, bytes) ∧
      withPools labels image.poolOffsets = .ok all ∧
      resolveItems labels all whole.items 0 = .ok image.intentions ∧
      whole.calls.mapM (resolveCall labels) = .ok image.calls ∧
      ContextAt p image ir ctx ∧
      Window whole (recipeCall ctx path ((tail.map ControlContext.point).headD .endFunction)
        destinations name args) start finish ∧
      s.machine.pc = a.imageBase + BitVec.ofNat 64 start ∧
      ∃ source ∈ ControlContext.function ctx.fn, source.path = path ∧
        source.source = .statement (.call destinations name args site) ∧ source.tail = tail.map ControlContext.point := by
  obtain ⟨whole, labels, bytes, all, ctx, path, fresh, output, before, after,
    lowered, gathered, pools, resolved, context, run, items, pc, calls, callsMap, source⟩ :=
    current_builder p candidate image static a ir s related destinations name args site tail todo
  refine ⟨whole, labels, bytes, all, ctx, path, itemBytes before,
    itemBytes before + itemBytes output.items.reverse, lowered, gathered, pools, resolved,
    callsMap, context, ⟨fresh, (), output, before, after, run, items, rfl, rfl, ?_, calls⟩, pc, source⟩
  intro node member
  have none := nodes_call ctx path ((tail.map ControlContext.point).headD .endFunction)
    destinations name args {fresh} () output run
  rw [none] at member
  cases member

#print axioms resumption_site
#print axioms current_call_window
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
