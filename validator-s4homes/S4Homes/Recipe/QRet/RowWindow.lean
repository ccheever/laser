import S4Homes.Recipe.QRet.RowResolution
import S4Homes.Recipe.QRet.Contracts

/-!
[observed] Shared-resolver slice splitting from S3, applied to the configured
Build type. This retains actual runs and actual instruction windows.
-- @ref LLP 0002.003#118-s4-the-route — split configured result and control slices.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.RowSyntax
open Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
set_option backward.isDefEq.respectTransparency false

def Submap (left right : Labels) : Prop := ∀ (name : Label) (value : Nat), left[name]? = some value → right[name]? = some value

theorem Submap.refl (labels : Labels) : Submap labels labels := fun _ _ h => h

theorem Submap.trans {a b c : Labels} (h : Submap a b) (g : Submap b c) : Submap a c :=
  fun name value hv => g name value (h name value hv)

theorem gather_preserves (items : List Item) (start : Nat) (initial final : Labels) (finish : Nat)
    (hw : initial.WF) (h : gatherLabels items start initial = .ok (final,finish)) :
    final.WF ∧ Submap initial final := by
  induction items generalizing start initial with
  | nil =>
    have he : (initial,start) = (final,finish) := Except.ok.inj h
    cases he
    exact ⟨hw,Submap.refl _⟩
  | cons item rest ih =>
    cases item with
    | label name =>
      simp only [gatherLabels] at h
      split at h
      · contradiction
      · rename_i hn
        obtain ⟨hf, hs⟩ := ih start (initial.insert name start) hw.insert h
        refine ⟨hf, ?_⟩
        intro key value hv
        apply hs key value
        rw [Std.TreeMap.Raw.getElem?_insert hw]
        have hne : Ord.compare name key ≠ .eq := by
          intro eq
          have same : name = key := Std.compare_eq_eq_iff_eq.mp eq
          subst key
          rw [Std.TreeMap.Raw.contains_eq_isSome_getElem? hw, hv] at hn
          exact hn rfl
        simp only [hne, ite_false, hv]
    | instruction i | branch link target | branchCond cond target | compareBranch width nz reg target | adr reg target =>
      simp only [gatherLabels] at h
      split at h
      · exact ih (start+4) initial hw h
      · contradiction

/-- Actual local label gathering, embedded in a possibly larger resolver. -/
def LabelsAt (items : List Item) (start finish : Nat) (code : Labels) : Prop :=
  ∃ initial final, initial.WF ∧ gatherLabels items start initial = .ok (final,finish) ∧ Submap final code

/-- Generalized only in its label resolver; all builder and image-slice
hypotheses are the same syntactic evidence required by ExpressionSlice. -/
def ActionSlice (image : Image) (action : Build Unit) (start finish : Nat) : Prop :=
  ∃ (fresh : Nat) (output : BuildState) (code all : Labels) (instructions : List Arm64.Instr),
    action.run {fresh} = .ok ((),output) ∧
    LabelsAt output.items.reverse start finish code ∧
    withPools code image.poolOffsets = .ok all ∧
    resolveItems code all output.items.reverse start = .ok instructions ∧
    start % 4 = 0 ∧ start+4*instructions.length ≤ 4*image.codeWords ∧
    (image.intentions.drop (start/4)).take instructions.length = instructions

/-- A slice with an explicit shared resolver, for relating a branch to its label. -/
def ActionSliceAt (image : Image) (code all : Labels) (action : Build Unit) (start finish : Nat) : Prop :=
  ∃ (fresh : Nat) (output : BuildState) (instructions : List Arm64.Instr),
    action.run {fresh} = .ok ((),output) ∧ LabelsAt output.items.reverse start finish code ∧
    withPools code image.poolOffsets = .ok all ∧
    resolveItems code all output.items.reverse start = .ok instructions ∧
    start % 4 = 0 ∧ start+4*instructions.length ≤ 4*image.codeWords ∧
    (image.intentions.drop (start/4)).take instructions.length = instructions

theorem ActionSliceAt.forget (image : Image) (code all : Labels) (action : Build Unit) (start finish : Nat)
    (h : ActionSliceAt image code all action start finish) : ActionSlice image action start finish := by
  obtain ⟨fresh,output,instructions,hb,hg,hp,hr,ha,hn,hs⟩ := h
  exact ⟨fresh,output,code,all,instructions,hb,hg,hp,hr,ha,hn,hs⟩

theorem ActionSlice.fix (image : Image) (action : Build Unit) (start finish : Nat)
    (h : ActionSlice image action start finish) : ∃ code all, ActionSliceAt image code all action start finish := by
  obtain ⟨fresh,output,code,all,instructions,hb,hg,hp,hr,ha,hn,hs⟩ := h
  exact ⟨code,all,fresh,output,instructions,hb,hg,hp,hr,ha,hn,hs⟩

def rebase (base delta : BuildState) : BuildState := {
  items := delta.items ++ base.items
  nodes := delta.nodes ++ base.nodes
  calls := delta.calls ++ base.calls
  fresh := delta.fresh }

def Framed (action : Build α) : Prop := ∀ initial,
  action.run initial = (action.run {fresh := initial.fresh}).map
    (fun (value,delta) => (value,rebase initial delta))

theorem framed_of_tail {action : Build α} (h : Tail action) : Framed action := by
  intro initial
  have eq : appendTail {fresh := initial.fresh} initial = initial := by cases initial; rfl
  have frame := h {fresh := initial.fresh} initial
  rw [eq] at frame
  exact frame

theorem gathered_size (items : List Item) (start : Nat) (labels output : Labels) (finish : Nat)
    (h : gatherLabels items start labels = .ok (output,finish)) :
    finish = start + itemBytes items := by
  have mapped := h
  rw [← QRet.gatherLabels_transport] at mapped
  simpa only [QRet.itemBytes_transport] using Simulation.Frames.gatherLabels_bytes _ _ _ _ _ mapped

theorem resolved_size (items : List Item) (labels all : Labels) (pc : Nat)
    (instructions : List Arm64.Instr) (h : resolveItems labels all items pc = .ok instructions) :
    4*instructions.length = itemBytes items := (resolveItems_length _ _ _ _ _ h).symm

theorem ActionSliceAt.sequence (image : Image) (code all : Labels) (prefix_ suffix : Build Unit) (start finish : Nat)
    (hf : Framed suffix) (hs : ActionSliceAt image code all (do prefix_; suffix) start finish) :
    ∃ middle, ActionSliceAt image code all prefix_ start middle ∧ ActionSliceAt image code all suffix middle finish := by
  obtain ⟨fresh, output, instructions, hb, hg, hp, hr, halign, hbound, hslice⟩ := hs
  change (do let (_,next) ← prefix_.run {fresh}; suffix.run next) = _ at hb
  cases hbp : prefix_.run {fresh} with
  | error e => simp [hbp, bind, Except.bind] at hb
  | ok result =>
    rcases result with ⟨unit, left⟩
    cases unit
    simp only [hbp, bind, Except.bind] at hb
    rw [hf left] at hb
    cases hbs : suffix.run {fresh := left.fresh} with
    | error e => simp [hbs, Except.map] at hb
    | ok result =>
      rcases result with ⟨unit,right⟩
      cases unit
      have same : rebase left right = output := by
        simpa only [hbs, Except.map, Except.ok.injEq, Prod.mk.injEq, true_and] using hb
      subst output
      have hitems : (rebase left right).items.reverse = left.items.reverse ++ right.items.reverse :=
        List.reverse_append
      obtain ⟨initial,final,hw,hg,hsub⟩ := hg
      rw [hitems] at hg hr
      rw [gatherLabels_append] at hg
      cases hgl : gatherLabels left.items.reverse start initial with
      | error e => simp [hgl, bind, Except.bind] at hg
      | ok pair =>
        rcases pair with ⟨labels,middle⟩
        have hgr : gatherLabels right.items.reverse middle labels = .ok (final,finish) := by
          simpa only [hgl, bind, Except.bind] using hg
        have hwl := (gather_preserves _ _ _ _ _ hw hgl).1
        have hsr := (gather_preserves _ _ _ _ _ hwl hgr).2
        have hsl : Submap labels code := hsr.trans hsub
        rw [resolveItems_append] at hr
        cases hrl : resolveItems code all left.items.reverse start with
        | error e => simp [hrl, bind, Except.bind] at hr
        | ok leftCode =>
          have hm : middle = start + 4*leftCode.length := by
            rw [gathered_size _ _ _ _ _ hgl, ← resolved_size _ _ _ _ _ hrl]
          rw [show start + itemBytes left.items.reverse = middle by
            exact (gathered_size _ _ _ _ _ hgl).symm] at hr
          cases hrr : resolveItems code all right.items.reverse middle with
          | error e => simp [hrl, hrr, bind, Except.bind] at hr
          | ok rightCode =>
            have same : leftCode ++ rightCode = instructions := by
              simpa [hrl, hrr, bind, Except.bind, pure, Except.pure] using hr
            subst instructions
            have hleft : (image.intentions.drop (start/4)).take leftCode.length = leftCode := by
              have hh := congrArg (fun xs : List Arm64.Instr => xs.take leftCode.length) hslice
              simpa [List.take_take, List.take_left, Nat.min_eq_left] using hh
            have hright : (image.intentions.drop (middle/4)).take rightCode.length = rightCode := by
              have hh := congrArg (fun xs : List Arm64.Instr => xs.drop leftCode.length) hslice
              rw [List.drop_append_of_le_length (Nat.le_refl _), List.drop_eq_nil_of_le (Nat.le_refl _),
                List.nil_append] at hh
              rw [hm]
              have hoff : (start+4*leftCode.length)/4 = start/4+leftCode.length := by omega
              rw [hoff]
              simpa [List.drop_take, List.drop_drop, List.length_append] using hh
            have htotal : start+4*(leftCode.length+rightCode.length) ≤ 4*image.codeWords := by
              simpa only [List.length_append] using hbound
            exact ⟨middle,
              ⟨fresh,left,leftCode,hbp,⟨initial,labels,hw,hgl,hsl⟩,hp,hrl,halign,by omega,hleft⟩,
              ⟨left.fresh,right,rightCode,hbs,⟨labels,final,hwl,hgr,hsub⟩,hp,hrr,by omega,by omega,hright⟩⟩

theorem gather_instructions (code : List Arm64.Instr) (start : Nat)
    (labels output : Labels) (finish : Nat)
    (h : gatherLabels (code.map Item.instruction) start labels = .ok (output, finish)) :
    output = labels ∧ finish = start + 4*code.length := by
  induction code generalizing start labels with
  | nil => simpa only [List.map_nil, gatherLabels, Except.ok.injEq, Prod.mk.injEq,
      List.length_nil, Nat.mul_zero, Nat.add_zero, eq_comm] using h
  | cons i rest ih =>
    simp only [List.map_cons, gatherLabels] at h
    split at h
    · obtain ⟨hl, he⟩ := ih (start+4) labels h
      exact ⟨hl, by simp only [List.length_cons]; omega⟩
    · contradiction

theorem resolve_instructions (code : List Arm64.Instr) (labels all : Labels)
    (start : Nat) : resolveItems labels all (code.map Item.instruction) start = .ok code := by
  induction code generalizing start with
  | nil => rfl
  | cons i rest ih => simp [resolveItems, resolveItem, ih, bind, Except.bind, pure, Except.pure]

theorem ActionSlice.code (image : Image) (action : Build Unit)
    (start finish : Nat) (code : List Arm64.Instr)
    (ha : ActionCode action code)
    (hs : ActionSlice image action start finish) :
    finish = start + 4*code.length ∧ start % 4 = 0 ∧
      start + 4*code.length ≤ 4*image.codeWords ∧
      (image.intentions.drop (start/4)).take code.length = code := by
  obtain ⟨fresh, output, labels, all, instructions, hb, hg, hp, hr, halign, hbound, hslice⟩ := hs
  obtain ⟨initial, final, hw, hg, hsub⟩ := hg
  rw [ha] at hb
  have he := congrArg Prod.snd (Except.ok.inj hb)
  dsimp only at he
  subst output
  simp only [List.append_nil, ← List.map_reverse, List.reverse_reverse] at hg hr
  obtain ⟨_, hfinish⟩ := gather_instructions code start initial final finish hg
  rw [resolve_instructions] at hr
  have hinstr := Except.ok.inj hr
  subst instructions
  exact ⟨hfinish, halign, hbound, hslice⟩

theorem ActionSliceAt.emit_instruction (image : Image) (code all : Labels) (item : Item)
    (instruction : Arm64.Instr) (start finish : Nat)
    (hitem : resolveItem code all start item = .ok (some instruction))
    (h : ActionSliceAt image code all (emit item) start finish) :
    finish = start+4 ∧ start % 4 = 0 ∧ start+4 ≤ 4*image.codeWords ∧
      (image.intentions.drop (start/4)).take 1 = [instruction] := by
  obtain ⟨fresh,output,instructions,hb,hg,hp,hr,ha,hn,hs⟩ := h
  change Except.ok ((),{items := [item],fresh}) = .ok ((),output) at hb
  have hout := congrArg Prod.snd (Except.ok.inj hb)
  dsimp only at hout
  subst output
  have hresolve : resolveItems code all [item] start = .ok [instruction] := by
    simp only [resolveItems, hitem, bind, Except.bind, pure, Except.pure]
  have same : instructions = [instruction] := by
    have hh : resolveItems code all [item] start = .ok instructions := hr
    exact (Except.ok.inj (hh.symm.trans hresolve))
  subst instructions
  obtain ⟨initial,final,hw,hg,hsub⟩ := hg
  have hfinish := gathered_size [item] start initial final finish hg
  have hsize := resolved_size [item] code all start [instruction] hresolve
  change 4 = itemBytes [item] at hsize
  exact ⟨by omega,ha,by simpa using hn,hs⟩


theorem gatherLabels_wf (items : List Item) (pc : Nat) (labels output : Labels) (endByte : Nat)
    (wf : labels.WF) (h : gatherLabels items pc labels = .ok (output,endByte)) : output.WF :=
  (gatherLabels_properties _ _ _ _ _ wf h).1

theorem ActionSliceAt.recipeExpression (image : Image) (ctx : Context) (depth : Nat) (expr : Expr)
    (code all : Labels) (start finish : Nat) (codeWF : code.WF)
    (names : image.poolOffsets.map (·.name) = ctx.program.constants.map (·.name))
    (slice : ActionSliceAt image code all (recipeExpression ctx depth expr) start finish) :
    QRet.ExpressionSlice image ctx depth expr start finish := by
  obtain ⟨fresh, output, instructions, run, labelsAt, pools, resolved, aligned, bound, window⟩ := slice
  obtain ⟨initial, final, wf, gathered, submap⟩ := labelsAt
  obtain ⟨localLabels, localRun, localWF, localExt⟩ := gatherLabels_local wf gathered
  have localGlobal : LabelsExtend localLabels code := labelsExtend_trans localExt submap
  obtain ⟨localAll, localPools, _, _⟩ := withPools_weaken image.poolOffsets localLabels code all
    localWF codeWF localGlobal pools
  have localFacts := withPools_properties image.poolOffsets localLabels localAll localWF localPools
  have globalFacts := withPools_properties image.poolOffsets code all codeWF pools
  obtain ⟨branches, references⟩ := expression_references ctx depth expr image.poolOffsets names run
  have resolution : resolveItems localLabels localAll output.items.reverse start =
      resolveItems code all output.items.reverse start := by
    apply resolveItems_congr
    · intro item hm target ht
      obtain ⟨offset, found⟩ := markedLabel_some Std.TreeMap.Raw.WF.empty localRun (branches item hm target ht)
      rw [found, localGlobal target offset found]
    · intro item hm target ht
      obtain ⟨pool, member, same⟩ := references item hm target ht
      subst target
      rw [localFacts.2.2 pool member, globalFacts.2.2 pool member]
  exact ⟨fresh, output, localLabels, localAll, instructions, run, localRun, localPools,
    resolution.trans resolved, aligned, bound, window⟩

theorem action_slice (image : Image) (items before suffix : List Item) (code all : Labels) (bytes : Nat)
    (gathered : gatherLabels (before ++ items ++ suffix) 0 {} = .ok (code, bytes))
    (pools : withPools code image.poolOffsets = .ok all)
    (resolved : resolveItems code all (before ++ items ++ suffix) 0 = .ok image.intentions)
    (extent : image.codeWords = image.intentions.length)
    (action : Build Unit) (fresh : Nat) (output : BuildState)
    (run : action.run {fresh} = .ok ((), output)) (outputItems : output.items.reverse = items) :
    ∃ finish, ActionSliceAt image code all action (itemBytes before) finish := by
  rw [List.append_assoc, gatherLabels_append] at gathered
  cases gb : gatherLabels before 0 {} with
  | error e => simp [gb, bind, Except.bind] at gathered
  | ok pair =>
    rcases pair with ⟨initial, start⟩
    have startEq : start = itemBytes before := by simpa using gathered_size before 0 {} initial start gb
    subst start
    have wf := gatherLabels_wf before 0 {} initial (itemBytes before) .empty gb
    have restGather : gatherLabels (items ++ suffix) (itemBytes before) initial = .ok (code, bytes) := by
      simpa only [gb, bind, Except.bind] using gathered
    rw [gatherLabels_append] at restGather
    cases gi : gatherLabels items (itemBytes before) initial with
    | error e => simp [gi, bind, Except.bind] at restGather
    | ok pair =>
      rcases pair with ⟨final, finish⟩
      have gs : gatherLabels suffix finish final = .ok (code, bytes) := by
        simpa only [gi, bind, Except.bind] using restGather
      have finalWF := gatherLabels_wf items _ initial final finish wf gi
      have submap : Submap final code := (gather_preserves suffix finish final code bytes finalWF gs).2
      rw [List.append_assoc, resolveItems_append] at resolved
      cases rb : resolveItems code all before 0 with
      | error e => simp [rb, bind, Except.bind] at resolved
      | ok beforeCode =>
        have beforeBytes := (resolveItems_length before 0 code all beforeCode rb).symm
        have restResolve : (do let rest ← resolveItems code all (items ++ suffix) (itemBytes before)
                               pure (beforeCode ++ rest)) = .ok image.intentions := by
          simpa only [rb, bind, Except.bind, Nat.zero_add] using resolved
        rw [resolveItems_append] at restResolve
        cases ri : resolveItems code all items (itemBytes before) with
        | error e => simp [ri, bind, Except.bind] at restResolve
        | ok instructions =>
          cases rs : resolveItems code all suffix (itemBytes before + itemBytes items) with
          | error e => simp [ri, rs, bind, Except.bind] at restResolve
          | ok suffixCode =>
            have whole : image.intentions = beforeCode ++ instructions ++ suffixCode := by
              simpa [ri, rs, bind, Except.bind, pure, Except.pure, List.append_assoc] using restResolve.symm
            refine ⟨finish, fresh, output, instructions, run, ?_, pools, ?_, ?_, ?_, ?_⟩
            · exact ⟨initial, final, wf, by simpa only [outputItems] using gi, submap⟩
            · simpa only [outputItems] using ri
            · omega
            · rw [extent, whole, List.length_append, List.length_append]; omega
            · rw [whole, ← beforeBytes]
              simp

#print axioms ActionSliceAt.sequence
end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.RowSyntax
