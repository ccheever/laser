import SClean.Split.Safety.ShadowEntry

/-!
[inferred] The nearby second image is an admitted promoted caller. Its
complete safe execution comes from the existing promotion theorem.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — construct the independent safe reference used for read provenance.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] SPromote.promotedImage SClean.cleanImage FragmentV1Machine.Overlay

theorem shadow_regions (run : Run) :
    ∀ region ∈ entryRegions lexerS3 (shadowInput run),
      region.NoWrap ∧ region.alignment > 0 ∧ region.base.toNat%region.alignment = 0 := by
  intro region member
  change region ∈ entryRegions lexerS3 (ReferenceEntry.input run.a (shadowBase run)) at member
  rw [ReferenceContract.split] at member
  rcases List.mem_append.mp member with fixed | special
  · exact run.contract.2.2.2.2.2.2.1 region (ReferenceContract.fixed_member run.a region fixed)
  · simp only [List.mem_cons,List.not_mem_nil,or_false] at special
    rcases special with rfl | rfl
    · refine ⟨(shadow_artifact run).noWrap,?_,(shadow_artifact run).aligned⟩
      change 4 > 0
      decide
    · change (ReferenceContract.pool (shadowBase run)).base.toNat+309 ≤ 2^64 ∧
        1 > 0 ∧ (ReferenceContract.pool (shadowBase run)).base.toNat%1 = 0
      rw [shadow_pool_base]
      have bound := run.space.bound
      dsimp [shadowBase]
      exact ⟨by omega,by decide,Nat.mod_one _⟩

theorem shadow_image_pool (run : Run) :
    (SPromote.ShiftedRegions.image (shadowInput run)).ImagePool (ReferenceContract.pool (shadowBase run)) := by
  refine ⟨rfl,rfl,rfl,rfl,rfl,?_,?_⟩
  · change (BitVec.ofNat 64 (shadowBase run)).toNat ≤ (ReferenceContract.pool (shadowBase run)).base.toNat
    rw [shadow_base_value,shadow_pool_base]
    omega
  · change (ReferenceContract.pool (shadowBase run)).base.toNat+309 ≤
      (BitVec.ofNat 64 (shadowBase run)).toNat+36252
    rw [shadow_base_value,shadow_pool_base]
    omega

theorem shadow_pairs (run : Run) :
    ∀ left ∈ entryRegions lexerS3 (shadowInput run), ∀ right ∈ entryRegions lexerS3 (shadowInput run),
      left ≠ right → left.Compatible right := by
  intro left leftMember right rightMember different
  change left ∈ entryRegions lexerS3 (ReferenceEntry.input run.a (shadowBase run)) at leftMember
  change right ∈ entryRegions lexerS3 (ReferenceEntry.input run.a (shadowBase run)) at rightMember
  rw [ReferenceContract.split] at leftMember rightMember
  rcases List.mem_append.mp leftMember with leftCommon | leftSpecial
  · rcases List.mem_append.mp rightMember with rightCommon | rightSpecial
    · exact run.contract.2.2.2.2.2.2.2.1 left (ReferenceContract.fixed_member run.a left leftCommon)
        right (ReferenceContract.fixed_member run.a right rightCommon) different
    · simp only [List.mem_cons,List.not_mem_nil,or_false] at rightSpecial
      apply SPromote.ShiftedCompatibility.compatible_symm
      rcases rightSpecial with rfl | rfl
      · exact Or.inl (shadow_separate run left (List.mem_append_left _ leftCommon)).1
      · exact Or.inl (shadow_separate run left (List.mem_append_left _ leftCommon)).2
  · rcases List.mem_append.mp rightMember with rightCommon | rightSpecial
    · simp only [List.mem_cons,List.not_mem_nil,or_false] at leftSpecial
      rcases leftSpecial with rfl | rfl
      · exact Or.inl (shadow_separate run right (List.mem_append_left _ rightCommon)).1
      · exact Or.inl (shadow_separate run right (List.mem_append_left _ rightCommon)).2
    · simp only [List.mem_cons,List.not_mem_nil,or_false] at leftSpecial rightSpecial
      rcases leftSpecial with rfl | rfl <;> rcases rightSpecial with rfl | rfl
      · exact False.elim (different rfl)
      · exact Or.inr (Or.inl (shadow_image_pool run))
      · exact Or.inr (Or.inr (shadow_image_pool run))
      · exact False.elim (different rfl)

theorem shadow_source_bytes (run : Run) (index : Nat) (bound : index < run.a.n+64) :
    (shadow run).machine.mem (run.a.source+BitVec.ofNat 64 index) =
      run.target.machine.mem (run.a.source+BitVec.ofNat 64 index) := by
  let source := SPromote.ShiftedSourceBytes.region run.a
  have member : source ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 run.a := List.mem_cons_self
  have nowrap := (run.contract.2.2.2.2.2.2.1 source (ReferenceContract.fixed_member run.a source member)).1
  exact shadow_preserve run source member _ (Hoare.CoreRules.region_offset_contains source nowrap index bound)

theorem shadow_contract (run : Run) : InputContract lexerS3 (shadowInput run) (shadow run).machine.mem := by
  have old := SPromote.ContractMemory.machine run.a run.memory run.target run.contract run.machine
  have pools := SPromote.CanonicalPools.matched lexerS3 SPromote.promotedImage.toArtifact (shadowInput run) (shadow run)
    (shadow_artifact run) SPromote.CanonicalPools.lexer_distinct SPromote.CanonicalPools.lexer_unique
  rcases old with ⟨max,cap,capMax,scratch,utf8,padding,_,_,names,_⟩
  refine ⟨max,cap,capMax,scratch,?_,?_,shadow_regions run,shadow_pairs run,?_,pools⟩
  · change Showcase.FragmentV1.utf8 ((List.range run.a.n).map (fun i =>
      (shadow run).machine.mem (run.a.source+BitVec.ofNat 64 i))) = true
    have same : (List.range run.a.n).map (fun i => (shadow run).machine.mem (run.a.source+BitVec.ofNat 64 i)) =
        (List.range run.a.n).map (fun i => run.target.machine.mem (run.a.source+BitVec.ofNat 64 i)) := by
      apply List.map_congr_left
      intro i member
      exact shadow_source_bytes run i (by have bound := List.mem_range.mp member; omega)
    rw [same]
    exact utf8
  · intro i bound
    change (shadow run).machine.mem (run.a.source+BitVec.ofNat 64 (run.a.n+i)) = 10
    rw [shadow_source_bytes run (run.a.n+i) (by omega)]
    exact padding i bound
  · have same : (entryRegions lexerS3 (shadowInput run)).map (·.name) = (entryRegions lexerS3 run.a).map (·.name) := by
      change (entryRegions lexerS3 (ReferenceEntry.input run.a (shadowBase run))).map (·.name) = _
      rw [ReferenceContract.split,SPromote.ShiftedRegions.split,PoolGeometry.clean_pools run.a run.target run.entry]
      simp only [List.map_append,List.map_cons,List.map_nil,SPromote.ShiftedRegions.image,ReferenceContract.pool]
    rw [same]
    exact names

theorem shadow_machine (run : Run) :
    MachineEntry lexerS3 SPromote.promotedImage.machine.mem SPromote.promotedImage.machine.initialized
      SPromote.promotedImage.machine.reg (shadowInput run) (shadow run).machine.mem (shadow run) :=
  ReferenceEntry.machine run.a (shadowBase run) run.memory run.target run.machine

theorem shadow_path (run : Run) : ∃ instructions,
    Word.Located SPromote.promotedImage instructions (shadow run) ∧
    Word.Safe instructions (shadow run) ∧
    SPromote.AccessClass.Path run.a.frames (BitVec.ofNat 64 (shadowBase run)) SPromote.Context.proposal.taken instructions (shadow run) ∧
    (Word.execute instructions (shadow run)).machine.pc = (shadow run).entry.machine.x 30 := by
  obtain ⟨_,_,_,_,instructions,_,_,_,located,safe,scope,returned,_,_⟩ :=
    PromotionWitness.paired (shadowInput run) (shadow run).machine.mem (shadow run)
      (shadow_contract run) (shadow_machine run) (shadow_artifact run)
  exact ⟨instructions,located,safe,scope,returned⟩

end SClean.Split.Safety
