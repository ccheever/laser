import S4Shape.Callee.PrepObstruction
import Validator.Showcase.LexerCore.RootIndentScan.ScanPrepare
import Validator.Showcase.LexerCore.RootInit.EntryFacts

/-!
[observed] S3's prepared root-to-scan call accepts any coherent root labels.
Relabeling the private root preserves actual successful preparation, while the
single-map EntryPair can become impossible.
-- @ref LLP 0002.003#118-s4-the-route — retain actual preparation in the root/cell interface counterexample.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules RootSplit.IndentScan

/-- The frozen raw root entry really has the coincidence used by the
obstruction. It remains true at every unchanged root frame prefix. -/
theorem frozen_root_state_coincides (pre : RootPre a before)
    (frame : c.frame = before.frame) (bundle : StateBundle c "s@5117" slots) : slots.ntok = slots.root := by
  obtain ⟨_,m,contract,start⟩ := pre
  have canonical := RootSplit.Init.entry_config start
  have first : c.frame.binding "s@5117.ntok" = .ok
      ⟨⟨"s@5117.ntok",.int .w64 .unsigned .size,"s@5117"⟩,slots.ntok,slots.root⟩ :=
    bundle.2.1 ("s@5117.ntok",⟨⟨"s@5117.ntok",.int .w64 .unsigned .size,"s@5117"⟩,slots.ntok,slots.root⟩)
      (by simp [LexState.names,stateBindings])
  rw [frame,canonical] at first
  have allocated : ∃ b, (RootSplit.Init.config a m).frame.binding "s@5117.ntok" = .ok b ∧ b.cell = b.root :=
    ⟨_,rfl,rfl⟩
  obtain ⟨b,lookup,coincides⟩ := allocated
  have same := Except.ok.inj (lookup.symm.trans first)
  rw [same] at coincides
  exact coincides

theorem live_relabelRoots (live : LiveFrame fn c) (ρ : Nat → Nat)
    (injective : Function.Injective ρ)
    (bounded : ∀ root, root < c.state.nextCell → ρ root < c.state.nextCell) :
    LiveFrame fn (relabelRoots ρ c) := by
  refine ⟨live.function,live.results,?_,?_,?_,?_,live.fresh,live.callers⟩
  · simpa only [relabelRoots,relabelFrameRoots,List.map_map,Function.comp_def,
      relabelBindingRoots] using live.shape
  · simpa only [Hoare.CoreRules.CellDistinct,relabelRoots,relabelFrameRoots,List.map_map,Function.comp_def,
      relabelBindingRoots] using live.distinct
  · intro b member
    obtain ⟨old,oldMember,rfl⟩ := List.mem_map.mp member
    exact ⟨(live.bounds old oldMember).1,bounded _ (live.bounds old oldMember).2⟩
  · intro b member e other
    obtain ⟨oldB,memberB,rfl⟩ := List.mem_map.mp member
    obtain ⟨oldE,memberE,rfl⟩ := List.mem_map.mp other
    exact (Function.Injective.eq_iff injective).trans (live.roots oldB memberB oldE memberE)

theorem scan_prepare_program (lookup : q.function "scan_line" = .ok LaserFragment.fn_934) :
    prepareCall q c dst "scan_line" args = prepareCall lexerS3 c dst "scan_line" args := by
  simp only [prepareCall,lookup,scan_lookup]

/-- This is an obstruction at a real pending root scan call. The premises are
the frozen proof's existing local facts, plus the corresponding target source
and token views. No failed preparation or malformed variant is assumed.

The target invocation can be relabeled within the existing parent interface;
both calls still prepare successfully, but no original PreparedPair exists.
-/
theorem root_scan_preparation_obstruction
    {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q LaserFragment.fn_935 LaserFragment.fn_935 P)
    (paired : Sync writes mutable i c d)
    (lookup : q.function "scan_line" = .ok LaserFragment.fn_934)
    (liveF : LiveFrame LaserFragment.fn_935 c) (liveV : LiveFrame LaserFragment.fn_935 d)
    (emptyF : c.callers = []) (emptyV : d.callers = [])
    (sourceF : Source i.af c) (sourceV : Source i.av d)
    (tokensF : Tokens i.af c) (tokensV : Tokens i.av d)
    (slotsF : StateSlots) (bundleF : StateBundle c "s@5117" slotsF)
    (coincides : slotsF.ntok = slotsF.root)
    (start finish : Nat)
    (endRead : c.frame.read c.state "$callArgument265" = .ok (u64 finish))
    (startRead : c.frame.read c.state "$callArgument266" = .ok (u64 start))
    (todoF : c.todo = .stmt (.call ["$callResult267"] "scan_line"
      [.buffer "b",.value (.local "$callArgument265"),.value (.local "$callArgument266"),
       .inout (LexState.names "s@5117"),.buffer "toks",.inout ["bad_col@6782"]] site) :: restF)
    (todoV : d.todo = .stmt (.call ["$callResult267"] "scan_line"
      [.buffer "b",.value (.local "$callArgument265"),.value (.local "$callArgument266"),
       .inout (LexState.names "s@5117"),.buffer "toks",.inout ["bad_col@6782"]] site) :: restV) :
    ∃ i' : Invocation q LaserFragment.fn_935 LaserFragment.fn_935 P,
      ∃ d' enteredF enteredV, i'.frozen = i.frozen ∧ i'.av = i.av ∧
        Sync writes mutable i' c d' ∧
        step lexerS3 c = .next enteredF ∧ step q d' = .next enteredV ∧
        ¬ Nonempty (PreparedPair q LaserFragment.fn_934 LaserFragment.fn_934 ScanPre c d') := by
  obtain ⟨slotsV,bundleV⟩ := root_state_bundle liveV
  have firstV : d.frame.binding "s@5117.ntok" = .ok
      ⟨⟨"s@5117.ntok",.int .w64 .unsigned .size,"s@5117"⟩,slotsV.ntok,slotsV.root⟩ :=
    bundleV.2.1 ("s@5117.ntok",⟨⟨"s@5117.ntok",.int .w64 .unsigned .size,"s@5117"⟩,slotsV.ntok,slotsV.root⟩) (by simp [LexState.names,stateBindings])
  have secondV : d.frame.binding "s@5117.nref" = .ok
      ⟨⟨"s@5117.nref",.int .w64 .unsigned .size,"s@5117"⟩,slotsV.nref,slotsV.root⟩ :=
    bundleV.2.1 ("s@5117.nref",⟨⟨"s@5117.nref",.int .w64 .unsigned .size,"s@5117"⟩,slotsV.nref,slotsV.root⟩) (by simp [LexState.names,stateBindings])
  have spareBound : slotsV.nref < i.variant.state.nextCell :=
    (i.entries.variantReady.2.2.2.2.1 _ (by
      rw [← paired.variantEffect.1]; exact Hoare.CoreRules.binding_member secondV)).1
  have rootBound : slotsV.root < i.variant.state.nextCell :=
    (i.entries.variantReady.2.2.2.2.1 _ (by
      rw [← paired.variantEffect.1]; exact Hoare.CoreRules.binding_member firstV)).2.1
  have different : slotsV.ntok ≠ slotsV.nref :=
    binding_cell_ne_of_name_ne liveV.distinct firstV secondV (by decide)
  let ρ := swapRootIds slotsV.root slotsV.nref
  have inj : Function.Injective ρ := swapRootIds_injective _ _
  have bounded := swapRootIds_bounded rootBound spareBound
  let i' := i.relabelPrivateRoots (by rfl) ρ inj bounded
  let d' := relabelRoots ρ d
  have pair' : Sync writes mutable i' c d' :=
    sync_relabelPrivateRoots i (by rfl) ρ inj bounded paired
  have live' : LiveFrame LaserFragment.fn_935 d' :=
    live_relabelRoots liveV ρ inj (swapRootIds_bounded
      (liveV.bounds _ (Hoare.CoreRules.binding_member firstV)).2 (liveV.bounds _ (Hoare.CoreRules.binding_member secondV)).1)
  obtain ⟨slots',bundle'⟩ := root_state_bundle live'
  have first' : d'.frame.binding "s@5117.ntok" = .ok
      ⟨⟨"s@5117.ntok",.int .w64 .unsigned .size,"s@5117"⟩,slots'.ntok,slots'.root⟩ :=
    bundle'.2.1 ("s@5117.ntok",⟨⟨"s@5117.ntok",.int .w64 .unsigned .size,"s@5117"⟩,slots'.ntok,slots'.root⟩) (by simp [LexState.names,stateBindings])
  have relabeled : d'.frame.binding "s@5117.ntok" = .ok
      ⟨⟨"s@5117.ntok",.int .w64 .unsigned .size,"s@5117"⟩,slotsV.ntok,slotsV.nref⟩ := by
    change (relabelFrameRoots ρ d.frame).binding _ = _
    rw [relabelRoots_binding,firstV]
    simp only [Except.map,relabelBindingRoots,ρ,swapRootIds,ite_true]
  have sameBinding := Except.ok.inj (first'.symm.trans relabeled)
  have separate : slots'.ntok ≠ slots'.root := by
    have cells := congrArg Binding.cell sameBinding
    have roots := congrArg Binding.root sameBinding
    change slots'.ntok = slotsV.ntok at cells
    change slots'.root = slotsV.nref at roots
    rw [cells,roots]
    exact different
  obtain ⟨badF,bindingF,declF⟩ := Hoare.CoreRules.binding_of_decl liveF.shape
    (show LaserFragment.fn_935.locals.find? (·.name == "bad_col@6782") =
      some ⟨"bad_col@6782",.int .w32 .unsigned .machine,"bad_col@6782"⟩ from rfl)
  obtain ⟨badV,bindingV,declV⟩ := Hoare.CoreRules.binding_of_decl live'.shape
    (show LaserFragment.fn_935.locals.find? (·.name == "bad_col@6782") =
      some ⟨"bad_col@6782",.int .w32 .unsigned .machine,"bad_col@6782"⟩ from rfl)
  have preparedF := scan_call_prepared i.af {c with todo := restF} slotsF badF start finish
    (Split.live_todo liveF _) emptyF sourceF tokensF bundleF bindingF declF endRead startRead
  have endV : d'.frame.read d'.state "$callArgument265" = .ok (u64 finish) := by
    rw [show d'.frame.read d'.state "$callArgument265" =
      d.frame.read d.state "$callArgument265" from relabelRoots_read ρ _ _ _]
    exact (paired.reads _).symm.trans endRead
  have startV : d'.frame.read d'.state "$callArgument266" = .ok (u64 start) := by
    rw [show d'.frame.read d'.state "$callArgument266" =
      d.frame.read d.state "$callArgument266" from relabelRoots_read ρ _ _ _]
    exact (paired.reads _).symm.trans startRead
  have preparedV := scan_call_prepared i.av {d' with todo := restV} slots' badV start finish
    (Split.live_todo live' _) emptyV sourceV tokensV bundle' bindingV declV endV startV
  rw [← scan_prepare_program lookup] at preparedV
  have stepF := step_call lexerS3 {c with todo := restF} _ _ _ _ site preparedF
  have stepV := step_call q {d' with todo := restV} _ _ _ _ site preparedV
  have restoredF : {c with todo := .stmt (.call ["$callResult267"] "scan_line"
      [.buffer "b",.value (.local "$callArgument265"),.value (.local "$callArgument266"),
       .inout (LexState.names "s@5117"),.buffer "toks",.inout ["bad_col@6782"]] site) :: restF} = c := by
    rw [← todoF]
  have restoredV : {d' with todo := .stmt (.call ["$callResult267"] "scan_line"
      [.buffer "b",.value (.local "$callArgument265"),.value (.local "$callArgument266"),
       .inout (LexState.names "s@5117"),.buffer "toks",.inout ["bad_col@6782"]] site) :: restV} = d' := by
    have todo : d'.todo = _ := todoV
    rw [← todo]
  rw [restoredF] at stepF
  rw [restoredV] at stepV
  exact ⟨i',d',_,_,rfl,rfl,pair',stepF,stepV,
    no_scan_preparedPair_of_root_mismatch start finish stepF stepV coincides separate⟩

#print axioms root_scan_preparation_obstruction
#print axioms frozen_root_state_coincides
end S4Shape.Callee
