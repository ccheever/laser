import S4Homes.R3.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.Literals
import S4Homes.R3.ExpressionProof.Split

/-!
[observed] Adapted from `Simulation/Expressions/Pure.lean`; S3 remains unchanged.
[inferred] Register-only expression suffixes compose with branchy child
expressions and preserve both memory bytes and initialization bits.
-- @ref LLP 0002.003#34-producers — compose expression recipes with their full evaluation footprint.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
open Showcase.FragmentV1 Recipe
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure PureCode (code : List Arm64.Instr) : Prop where
  linear : Recipe.linear code = true
  mem : ∀ s : Arm64.State, (Lower.execList code s).mem = s.mem
  sp : ∀ s : Arm64.State, (Lower.execList code s).sp = s.sp
  v : ∀ s : Arm64.State, (Lower.execList code s).v = s.v
  other : ∀ (s : Arm64.State) (r : Fin 31), r ≠ 0 → r ≠ 1 →
    (Lower.execList code s).x r = s.x r
  access : ∀ i ∈ code, ∀ state, Lower.accesses i state = []

theorem PureCode.append {xs ys : List Arm64.Instr} (hx : PureCode xs) (hy : PureCode ys) :
    PureCode (xs++ys) where
  linear := by simp only [linear_append, hx.linear, hy.linear, Bool.true_and]
  mem s := by rw [Lower.execList_append, hy.mem, hx.mem]
  sp s := by rw [Lower.execList_append, hy.sp, hx.sp]
  v s := by rw [Lower.execList_append, hy.v, hx.v]
  other s r h0 h1 := by rw [Lower.execList_append, hy.other _ r h0 h1, hx.other _ r h0 h1]
  access i hi state := by
    rcases List.mem_append.mp hi with hi | hi
    · exact hx.access i hi state
    · exact hy.access i hi state

theorem PureCode.nil : PureCode [] where
  linear := rfl
  mem _ := rfl
  sp _ := rfl
  v _ := rfl
  other _ _ _ _ := rfl
  access _ hi := by cases hi

theorem PureCode.constant (dst : Fin 31) (h : dst = 0 ∨ dst = 1) (value : Addr) :
    PureCode (compactConstant dst value) where
  linear := compactConstant_linear _ _
  mem _ := compactConstant_mem _ _ _
  sp _ := compact_sp _ _ _
  v _ := compact_v _ _ _
  other s r h0 h1 := compactConstant_other _ _ _ _ (by rcases h with rfl | rfl <;> assumption)
  access := by
    unfold compactConstant widePart
    split <;> split <;> split
    all_goals
      intro i hi state
      simp only [List.mem_append, List.mem_cons, List.not_mem_nil, or_false] at hi
      repeat' first | (rcases hi with hi | hi) | (subst i)
      all_goals rfl

/-- Every pure suffix preserves all ghost initialization bits exactly. -/
theorem PureCode.initialized {code : List Arm64.Instr} (h : PureCode code)
    (s : FragmentV1Machine.State) : (Word.execute code s).initialized = s.initialized := by
  apply execute_initialized_of_noStores
  intro i hi state
  apply List.eq_nil_iff_forall_not_mem.mpr
  intro pair hp
  have ha := Word.store_access i state pair.1 pair.2 hp
  rw [h.access i hi state] at ha
  cases ha

/-- The child is evaluated one recursive level deeper. A pure suffix then
restores the parent's complete expression postcondition. -/
theorem extend_pure (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Certificate.Context) (depth start finish : Nat) (expr child : Expr)
    (suffix : FragmentV1Alloc.Build Unit) (code : List Arm64.Instr) (childValue value : Value)
    (he : ExpressionProof.expression ctx depth expr = (do ExpressionProof.expression ctx (depth+1) child; suffix))
    (ha : ActionCode suffix code) (hpure : PureCode code)
    (hs : Slice image ctx depth expr start finish)
    (ih : ∀ middle, Slice image ctx (depth+1) child start middle →
      Result p image a ir s ctx (depth+1) middle childValue)
    (hv : ∀ t : Arm64.State, t.x 0 = valueBits childValue →
      (Lower.execList code t).x 0 = valueBits value) :
    Result p image a ir s ctx depth finish value := by
  obtain ⟨middle, hchild, hfinish, halign, hslice⟩ := slice_suffix image ctx depth (depth+1)
    expr child start finish suffix code he ha hs
  obtain ⟨t, hpath, hpc, hvalue, hdata, hframe, hold⟩ := ih middle hchild
  have hsnap : t.entry.input = a := by obtain ⟨pc, hh⟩ := hdata; exact hh.snapshot.1
  have hlocated := located_slice image a t middle code hpure.linear hslice halign hsnap hpc
  have hsafe := Word.safe_of_no_access code t hpure.access
  have hmemory : (Word.execute code t).machine.mem = t.machine.mem := by
    rw [Word.execute_machine]; exact hpure.mem _
  have hinit := hpure.initialized t
  have hresult : Result p image a ir t ctx depth finish value := by
    apply result_readOnly p image a ir t ctx depth finish value code h.allocation hdata hlocated hsafe
    · rw [Word.execute_machine, linear_pc _ _ hpure.linear, hpc, hfinish,
        BitVec.ofNat_add, BitVec.add_assoc]
    · rw [Word.execute_machine]; exact hv t.machine hvalue
    · exact hmemory
    · exact hinit
    · rw [Word.execute_machine]; exact hpure.sp _
    · rw [Word.execute_machine]; exact hpure.v _
    · intro r h0 h1 _ _; rw [Word.execute_machine]; exact hpure.other _ _ h0 h1
  obtain ⟨u, htail, hpcu, hvalueu, hdatau, hframeu, holdu⟩ := hresult
  refine ⟨u, hpath.trans htail, hpcu, hvalueu, hdatau, ?_, ?_⟩
  · intro addr ho
    obtain ⟨hmt,hint⟩ := hframe addr (fun k hk hkl j hj => ho k (by omega) hkl j hj)
    obtain ⟨hmu,hinu⟩ := hframeu addr ho
    exact ⟨hmu.trans hmt, hinu.trans hint⟩
  · intro k hk hkl
    obtain ⟨hmt,hint⟩ := hold k (by omega) hkl
    obtain ⟨hmu,hinu⟩ := holdu k hk hkl
    exact ⟨hmu.trans hmt, fun j hj => (hinu j hj).trans (hint j hj)⟩

#print axioms extend_pure
end Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
