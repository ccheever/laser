import S4Shape.V2.EntryPools
import S4Shape.V2.Composition
import S4Shape.V2.Compilation

-- @ref LLP 0002.003#115-for-ccheever — paired root entry uses exactly the same a,m; validation follows from the existing compilation row.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1 Lower.FragmentV1Alloc
open EntryProof
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem frozen_prepared (a : EntryInput) (m : Mem) :
    ∃ c, entryStart lexerS3 a m = .ok c ∧ RootPrepared LaserFragment.fn_935 a m c := by
  obtain ⟨c,start,prepared⟩ := prepared_start lexerS3 LaserFragment.fn_935 "lex_spans"
    rfl rfl (by decide) (by decide) (by decide) rfl rfl a m
  refine ⟨c,?_,prepared⟩
  unfold entryStart startChecked
  rw [lexerS3_programContract.1]
  exact start

theorem variant_prepared (validated : shapeProgram.validate = .ok ()) (a : EntryInput) (m : Mem) :
    ∃ d, entryStart shapeProgram a m = .ok d ∧ RootPrepared shapeRoot a m d := by
  have local0 := root_local "n@4773" (by decide)
  have local1 := root_local "tok_cap@4807" (by decide)
  obtain ⟨d,started,prepared⟩ := prepared_start shapeProgram shapeRoot "lex_spans"
    root_exact root_params root_local_checks.1 root_local_checks.2.1 root_local_checks.2.2
    (local0.trans rfl) (local1.trans rfl) a m
  refine ⟨d,?_,prepared⟩
  unfold entryStart startChecked
  rw [validated,entry_eq]
  change start shapeProgram "lex_spans" [("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)]
    (entryBuffers shapeProgram a) m (entryInitialized shapeProgram a) = .ok d
  rw [buffers_eq,initialized_eq]
  exact started

private theorem no_inout (ns : List Name) : Param.inout ns ∉ LaserFragment.fn_935.params := by
  change Param.inout ns ∉ [.buffer ⟨"b","u8",false⟩,.value "n@4773",
    .buffer ⟨"toks","Token",true⟩,.value "tok_cap@4807",
    .buffer ⟨"refs","Refusal",true⟩,.buffer ⟨"levels","Level",true⟩,
    .buffer ⟨"saved","Level",true⟩]
  simp

theorem prepared_pair (frozen : RootPrepared LaserFragment.fn_935 a m c)
    (variant : RootPrepared shapeRoot a m d) :
    Nonempty (EntryPair LaserFragment.fn_935 shapeRoot (Public a) c d) := by
  have formalNames : LaserFragment.fn_935.params.flatMap paramNames = ["n@4773","tok_cap@4807"] := rfl
  have cellMap : CellMap LaserFragment.fn_935 c d := {
    owns := fun _ => False
    rename := id
    injective := by intros; contradiction
    callers := by intro caller member; rw [frozen.callers] at member; contradiction
    inouts := by intro ns member; exact False.elim (no_inout ns member)
    bounds := by intros; contradiction
    values := by intros; contradiction
    publicOnly := by intros; contradiction
    frozenSeparation := by intros; contradiction
    variantSeparation := by intros; contradiction }
  refine ⟨⟨frozen.ready,variant.ready,root_params,frozen.bindings,variant.bindings,?_,?_,?_,?_,?_,?_,cellMap,?_,?_⟩⟩
  · rw [variant.buffers]
    exact Hoare.nodup_distinct (Simulation.Boundary.entryStart_distinct_buffers
      lexerS3 a m _ (Validator.S3.entry_start a m))
  · intro caller member
    rw [variant.callers] at member
    contradiction
  · intro caller member
    rw [variant.callers] at member
    contradiction
  · intro name member
    rw [formalNames] at member
    rcases List.mem_cons.mp member with rfl | member
    · exact (frozen.inputs ("n@4773",u64 a.n) (by simp)).trans
        (variant.inputs ("n@4773",u64 a.n) (by simp)).symm
    · have eq : name = "tok_cap@4807" := by simpa using member
      subst name
      exact (frozen.inputs ("tok_cap@4807",u64 a.tokenCapacity) (by simp)).trans
        (variant.inputs ("tok_cap@4807",u64 a.tokenCapacity) (by simp)).symm
  · intro spec member
    simp only [Frame.buffer,frozen.buffers,variant.buffers]
  · intro pool member
    simp only [Frame.buffer,frozen.buffers,variant.buffers]
  · intro ns member
    exact False.elim (no_inout ns member)
  · intro addr visible
    exact ⟨by rw [frozen.memory,variant.memory],by rw [frozen.initialized,variant.initialized]⟩

/-- Validation is positive program evidence already supplied by successful
compilation. It does not strengthen the root's caller contract. -/
theorem entry_transport (validated : shapeProgram.validate = .ok ()) : EntryTransport := by
  intro a m contract
  have frozenContract : InputContract lexerS3 a m := by
    rw [← input_contract_eq]
    exact contract
  obtain ⟨c,startF,preparedF⟩ := frozen_prepared a m
  obtain ⟨d,startV,preparedV⟩ := variant_prepared validated a m
  exact ⟨c,d,⟨rfl,m,frozenContract,startF⟩,startF,startV,preparedF.memory,preparedV.memory,
    prepared_pair preparedF preparedV,prepared_pools preparedV frozenContract⟩

/-- Paired entry follows from StaticRows.compiles, so the canonical assembly
carries no independent entry hypothesis. -/
theorem entry_transport_of_compile
    (compiled : compiler.compile shapeProgram = .ok shapeImage) : EntryTransport :=
  entry_transport (program_contract_of_compile compiled).1

#print axioms frozen_prepared
#print axioms variant_prepared
#print axioms prepared_pair
#print axioms entry_transport
#print axioms entry_transport_of_compile
end S4Shape.V2
