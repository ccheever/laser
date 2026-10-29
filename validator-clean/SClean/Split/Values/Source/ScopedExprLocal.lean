/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedExprLocal.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedExprResult
import SClean.Split.Values.Source.FreeRecipes
import S4Homes.Recipe.ExpressionProof.Inputs
import S4Homes.Recipe.ExpressionProof.Slices
import S4Homes.Recipe.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.LoadFrame

/-!
[inferred] Strengthen the existing atomic local-S4Homes.Recipe.ExpressionProof.expression proof with public
scope. The original value, alias and home-relation arguments are retained.
[inferred] Local expressions use the unique canonical home from the runtime
relation. Indirect loads are safe because their targets are checked ancestor slots.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — scalar local expressions preserve the complete source relation.
-/
namespace SClean.Split.Values.Source.ScopedExpr
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1
open S4Homes S4Homes.R3 S4Homes.R3.ExpressionProof
open S4Homes.Recipe.ExpressionProof
open Showcase.FragmentV1 FragmentV1Machine Validator.Lower.FragmentV1.Recipe
open Validator.Lower.FragmentV1.Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

private theorem homeCode_noStores (layout : FunctionFrame) (home : Home) :
    ∀ i ∈ homeCode layout home, ∀ state, Arm64.Conformance.stores i state = [] := by
  unfold homeCode R3.readHomeCode
  split
  · intro i hi state
    rcases List.mem_append.mp hi with hi | hi
    · exact compactLoad_noStores _ _ _ _ i hi state
    · exact compactLoad_noStores _ _ _ _ i hi state
  · cases he : home.register with
    | some r => intro i hi state; have eq := List.mem_singleton.mp hi; subst i; rfl
    | none => exact compactLoad_noStores _ _ _ _

private theorem homeCode_linear (layout : FunctionFrame) (home : Home) :
    linear (homeCode layout home) = true := by
  unfold homeCode R3.readHomeCode
  split
  · simp only [linear_append, compactLoad_linear, Bool.true_and]
  · cases he : home.register with
    | some r => rfl
    | none => exact compactLoad_linear _ _ _ _

private theorem homeCode_mem (layout : FunctionFrame) (home : Home) (s : Arm64.State)
    (ht : home.ty ≠ .lane128) : (Lower.execList (homeCode layout home) s).mem = s.mem := by
  unfold homeCode R3.readHomeCode
  split
  · rw [Lower.execList_append, compactMemoryAt_load_mem _ _ _ _ _ (by decide),
      compactMemoryAt_load_mem _ .x _ _ _ (by decide)]
  · cases he : home.register with
    | some r => simp only [Lower.execList_cons, Lower.execList_nil, move_correct, write_reg_mem]
    | none => exact compactMemoryAt_load_mem _ _ _ _ _ (by decide)

private theorem homeCode_other (layout : FunctionFrame) (home : Home) (s : Arm64.State)
    (ht : home.ty ≠ .lane128) (r : Fin 31) (h0 : r ≠ 0) (h16 : r ≠ 16) (h17 : r ≠ 17) :
    (Lower.execList (homeCode layout home) s).x r = s.x r := by
  unfold homeCode R3.readHomeCode
  split
  · rw [Lower.execList_append,
      compactMemoryAt_load_other _ _ 0 16 r _ (by decide) h0 h17,
      compactMemoryAt_load_other _ .x 16 6 r _ (by decide) h16 h17]
  · cases he : home.register with
    | some q =>
      rw [Lower.execList_cons, Lower.execList_nil, move_correct, write_reg_other s 0 r _ h0]
    | none => exact compactMemoryAt_load_other _ _ _ _ _ _ (by decide) h0 h17

private theorem homeCode_sp (layout : FunctionFrame) (home : Home) (s : Arm64.State)
    (ht : home.ty ≠ .lane128) : (Lower.execList (homeCode layout home) s).sp = s.sp := by
  unfold homeCode R3.readHomeCode
  split
  · rw [Lower.execList_append, compactLoad_sp _ _ _ _ _ (by decide),
      compactLoad_sp _ .x _ _ _ (by decide)]
  · cases he : home.register with
    | some r => simp only [Lower.execList_cons, Lower.execList_nil, move_correct, write_reg_sp]
    | none => exact compactLoad_sp _ _ _ _ _ (by decide)

private theorem homeCode_v (layout : FunctionFrame) (home : Home) (s : Arm64.State)
    (ht : home.ty ≠ .lane128) : (Lower.execList (homeCode layout home) s).v = s.v := by
  unfold homeCode R3.readHomeCode
  split
  · rw [Lower.execList_append, compactLoad_v _ _ _ _ _ (by decide),
      compactLoad_v _ .x _ _ _ (by decide)]
  · cases he : home.register with
    | some r => simp [move_correct, Arm64.State.writeX]
    | none => exact compactLoad_v _ _ _ _ _ (by decide)

private theorem slot_allowed (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (hd : DataRel p image a ir s)
    (ha : AllocationValid p image.allocation) (layout : FunctionFrame) (hl : layout ∈ image.allocation.frames)
    (off : Nat) (ho : off ∈ layout.slots)
    (hi : SlotInitialized s (a.frames+BitVec.ofNat 64 (layout.offset+off))) :
    FragmentV1Machine.AccessAllowed s ⟨true,a.frames+BitVec.ofNat 64 (layout.offset+off),8⟩ := by
  obtain ⟨pc, hs⟩ := hd
  apply slot_access p a s _ true hs.frameBase ?_ hs.artifactEntry.frameNoWrap
    (allocation_slot_bound p image.allocation ha layout hl off ho) (fun _ => hi)
  rw [show s.entry.regions = entryRegions p a from hs.snapshot.2]
  exact privateFrameRegion_mem p a

private theorem homeCode_safe (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : S4Homes.Recipe.ExpressionProof.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Certificate.Context) (name : Name) (value : Value) (home : Home)
    (hc : S4Homes.Recipe.ExpressionProof.ContextAt p image ir ctx) (hd : DataRel p image a ir s)
    (hh : S4Homes.Recipe.ExpressionProof.contextHome ctx name = .ok home)
    (heval : ir.frame.read ir.state name = .ok value) : Word.Safe (homeCode ctx.frame home) s := by
  obtain ⟨hhome, htype, hvalue⟩ := S4Homes.Recipe.ExpressionProof.local_input p candidate image h a ir s ctx name value home hc hd hh heval
  obtain ⟨pc, hs⟩ := hd
  have hb : s.machine.x 6 = a.frames := hs.frameBase
  have hslot : home.offset ∈ ctx.frame.slots := by simp [FunctionFrame.slots, List.mem_map.mpr ⟨home,hhome,rfl⟩]
  unfold homeCode R3.readHomeCode
  split
  · rename_i hind
    have hind : home.indirect = true := hind
    have hslotInit : SlotInitialized s (homeAddress a ctx.frame home) := by
      obtain ⟨binding, hb, hn, hv⟩ := Expression.read_binding ir.frame ir.state name value heval
      obtain ⟨layout, hl, hf, bindings, _⟩ := hs.current
      have sameLayout := frame_unique p image h.valid h.allocation layout ctx.frame hl
        hc.2.2.2.2.1 (hf.trans hc.2.2.2.2.2.1.symm)
      subst layout
      obtain ⟨actual, ham, han, _, aliases, _⟩ := bindings binding hb
      obtain ⟨_, hname⟩ := contextHome_member p image ir ctx hc name home hh
      have sameHome : actual = home := Showcase.FragmentV1.Hoare.CoreRules.name_injective
        (context_home_names p image ir ctx hc h.allocation) ham hhome
        (han.trans (hn.trans hname.symm))
      subst actual
      exact (aliases hind).1
    have hslotAccess := slot_allowed p image a ir s ⟨pc,hs⟩ h.allocation ctx.frame
      hc.2.2.2.2.1 home.offset hslot hslotInit
    apply (Word.safe_append _ _ s).mpr
    refine ⟨compactLoad_safe s .x 16 6 _ (by decide) (by decide) ?_, ?_⟩
    · simpa only [hb] using hslotAccess
    · let middle := Word.execute (compactMemoryAt true .x 16 6 (ctx.frame.offset+home.offset)) s
      apply compactLoad_safe middle .x 0 16 0 (by decide) (by decide)
      obtain ⟨ancestor, ha, ahome, hah, htarget⟩ :=
        S4Homes.Recipe.ExpressionProof.local_alias p candidate image h a ir s ctx name value home hc ⟨pc,hs⟩ hh heval hind
      have hinit : SlotInitialized s (homeAddress a ancestor ahome) := by
        have hv : SlotInitialized s (s.machine.mem.readLE (homeAddress a ctx.frame home) 8) := by
          have hv := hvalue
          simp only [hind, Bool.not_true, Bool.and_false, Bool.false_eq_true, ite_false,
            ite_true] at hv
          exact hv.1
        exact htarget ▸ hv
      have haoff : ahome.offset ∈ ancestor.slots := by simp [FunctionFrame.slots, List.mem_map.mpr ⟨ahome,hah,rfl⟩]
      have hallowed := slot_allowed p image a ir s ⟨pc,hs⟩ h.allocation ancestor ha ahome.offset haoff hinit
      have hm : middle.initialized = s.initialized := execute_initialized_of_noStores _ _ (compactLoad_noStores _ _ _ _)
      have hx : middle.machine.x 16 = homeAddress a ancestor ahome := by
        rw [Word.execute_machine, compactMemoryAt_load _ .x 16 6 _ (by decide) (by decide), hb]
        exact htarget
      change FragmentV1Machine.AccessAllowed middle ⟨true,middle.machine.x 16 + BitVec.ofNat 64 0,8⟩
      have hz (x : Addr) : x + BitVec.ofNat 64 0 = x := BitVec.add_zero x
      rw [hx, hz]
      have hentry : middle.entry = s.entry := Word.execute_entry _ _
      simpa only [FragmentV1Machine.AccessAllowed, hentry, hm, homeAddress] using hallowed
  · rename_i hind
    have hind : home.indirect = false := Bool.eq_false_iff.mpr hind
    cases hr : home.register with
    | some r => simp [Word.Safe, move, Lower.accesses]
    | none =>
      have hslotInit : SlotInitialized s (homeAddress a ctx.frame home) := by
        have hv := hvalue
        simp only [hind, hr, Option.isSome_none, Bool.false_and, Bool.false_eq_true,
          ite_false] at hv
        exact hv.1
      have hslotAccess := slot_allowed p image a ir s ⟨pc,hs⟩ h.allocation ctx.frame
        hc.2.2.2.2.1 home.offset hslot hslotInit
      apply compactLoad_safe s .x 0 6 _ (by decide) (by decide)
      simpa only [hb] using hslotAccess

/-- Every successfully generated local leaf satisfies the full shared result. -/
theorem local_correct (frame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : S4Homes.Recipe.ExpressionProof.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Certificate.Context) (depth start finish : Nat) (name : Name) (value : Value)
    (hc : S4Homes.Recipe.ExpressionProof.ContextAt p image ir ctx) (hd : DataRel p image a ir s)
    (small : p.entry.frameBytes ≤ 32768)
    (hs : S4Homes.Recipe.ExpressionProof.Slice image ctx depth (.local name) start finish)
    (hpc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start)
    (heval : Showcase.FragmentV1.eval ir.frame ir.state (.local name) = .ok value) :
    Result frame codeBase p image a ir s ctx depth finish value := by
  have hdepth : ¬ depth ≥ 64 := by
    intro hn
    obtain ⟨fresh, output, labels, all, instructions, hb, _⟩ := hs
    have fail : S4Homes.Recipe.ExpressionProof.expression ctx depth (.local name) =
        throw (.unsupported "expression nesting exceeds 64 temporaries") := by
      rw [S4Homes.Recipe.ExpressionProof.expression]
      simp only [hn, ite_true]
      rfl
    rw [fail] at hb
    cases hb
  obtain ⟨home, hh⟩ : ∃ home, S4Homes.Recipe.ExpressionProof.contextHome ctx name = .ok home := by
    obtain ⟨fresh, output, labels, all, instructions, hb, _⟩ := hs
    cases hh : S4Homes.Recipe.ExpressionProof.contextHome ctx name with
    | error e =>
      simp only [S4Homes.Recipe.ExpressionProof.expression, hdepth, ite_false, hh] at hb
      cases hb
    | ok home => exact ⟨home,rfl⟩
  obtain ⟨hhome, htype, hvalue⟩ := S4Homes.Recipe.ExpressionProof.local_input p candidate image h a ir s ctx name value home hc hd hh heval
  have ht := S4Homes.Recipe.ExpressionProof.context_home_scalar p candidate image h ir ctx hc home hhome
  have ha : R3.ActionCode (S4Homes.Recipe.ExpressionProof.expression ctx depth (.local name)) (homeCode ctx.frame home) := by
    have eq : S4Homes.Recipe.ExpressionProof.expression ctx depth (.local name) = (S4Homes.readHome nozeroWide) ctx.frame home 0 := by
      rw [S4Homes.Recipe.ExpressionProof.expression]
      simp only [hdepth, ite_false, hh]
      rfl
    rw [eq]
    exact homeCode_recipe ctx.frame home ht
  obtain ⟨hfinish, halign, _, hslice⟩ := S4Homes.Recipe.ExpressionProof.slice_action image ctx depth (.local name) start finish _ ha hs
  obtain ⟨pc, hdata⟩ := hd
  apply result_readOnly frame codeBase p image a ir s ctx depth finish value (homeCode ctx.frame home)
    h.allocation ⟨pc,hdata⟩
  · have slot : home.offset ∈ ctx.frame.slots := by
      simp [FunctionFrame.slots,List.mem_map.mpr ⟨home,hhome,rfl⟩]
    have bounds := FreeRecipes.allocated_slot p image.allocation h.allocation small ctx.frame hc.2.2.2.2.1 home.offset slot
    exact EntryScope.free_path frame codeBase _ s (FreeRecipes.read_home ctx.frame home bounds.1 bounds.2)
  · exact located_slice image a s start _ (homeCode_linear _ _) hslice halign hdata.snapshot.1 hpc
  · exact homeCode_safe p candidate image h a ir s ctx name value home hc ⟨pc,hdata⟩ hh heval
  · rw [Word.execute_machine, linear_pc _ _ (homeCode_linear _ _), hpc, hfinish,
      BitVec.ofNat_add, BitVec.add_assoc]
  · rw [Word.execute_machine]
    apply homeCode_value a ctx.frame home s.machine value ht htype hdata.frameBase
    unfold R3.HomeValue
    split at hvalue
    · rename_i hp
      simpa only [if_pos hp] using hvalue
    · rename_i hp
      simpa only [if_neg hp] using hvalue.2
  · rw [Word.execute_machine]; exact homeCode_mem _ _ _ ht
  · exact execute_initialized_of_noStores _ _ (homeCode_noStores _ _)
  · rw [Word.execute_machine]; exact homeCode_sp _ _ _ ht
  · rw [Word.execute_machine]; exact homeCode_v _ _ _ ht
  · intro r h0 _ h16 h17
    rw [Word.execute_machine]
    exact homeCode_other _ _ _ ht r h0 h16 h17

#print axioms local_correct
end SClean.Split.Values.Source.ScopedExpr

