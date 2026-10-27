import S4Shape.Callee.Local
import S4Shape.V2.Entry
import SInline.Compilation
import SInline.Boundary
import SInline.Projection

-- @ref LLP 0002.003#115-for-ccheever — paired root entry uses exactly the same a,m; validation follows from the existing compilation row.
namespace SInline.EntryProof
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1 Lower.FragmentV1Alloc
open S4Shape S4Shape.V2.EntryProof
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem root_exact : inlineProgram.function "lex_spans" = .ok inlineRoot := rfl

theorem root_local (name : Name) (member : Param.value name ∈ LaserFragment.fn_935.params) :
    inlineRoot.locals.find? (·.name == name) = LaserFragment.fn_935.locals.find? (·.name == name) := by
  have alternatives : name = "n@4773" ∨ name = "tok_cap@4807" := by
    simpa [LaserFragment.fn_935] using member
  rcases alternatives with rfl | rfl <;> rfl

theorem root_local_checks : distinct (inlineRoot.locals.map (·.name)) = true ∧
    inlineRoot.locals.all (·.ty.valid) = true ∧ inlineRoot.results.all Ty.valid = true := by
  decide +kernel

theorem variant_prepared (validated : inlineProgram.validate = .ok ()) (a : EntryInput) (m : Mem) :
    ∃ d, entryStart inlineProgram a m = .ok d ∧ RootPrepared inlineRoot a m d := by
  have local0 := root_local "n@4773" (by decide)
  have local1 := root_local "tok_cap@4807" (by decide)
  obtain ⟨d,started,prepared⟩ := prepared_start inlineProgram inlineRoot "lex_spans"
    root_exact (root_params.trans S4Shape.V2.EntryProof.root_params) root_local_checks.1 root_local_checks.2.1 root_local_checks.2.2
    (local0.trans rfl) (local1.trans rfl) a m
  refine ⟨d,?_,prepared⟩
  unfold entryStart startChecked
  rw [validated,entry_eq]
  change start inlineProgram "lex_spans" [("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)]
    (entryBuffers inlineProgram a) m (entryInitialized inlineProgram a) = .ok d
  rw [buffers_eq,initialized_eq]
  exact started

private theorem no_inout (ns : List Name) : Param.inout ns ∉ LaserFragment.fn_935.params := by
  change Param.inout ns ∉ [.buffer ⟨"b","u8",false⟩,.value "n@4773",
    .buffer ⟨"toks","Token",true⟩,.value "tok_cap@4807",
    .buffer ⟨"refs","Refusal",true⟩,.buffer ⟨"levels","Level",true⟩,
    .buffer ⟨"saved","Level",true⟩]
  simp

theorem prepared_pair (frozen : RootPrepared LaserFragment.fn_935 a m c)
    (variant : RootPrepared inlineRoot a m d) :
    Nonempty (EntryPair LaserFragment.fn_935 inlineRoot (Public a) c d) := by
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
  refine ⟨⟨frozen.ready,variant.ready,(root_params.trans S4Shape.V2.EntryProof.root_params),frozen.bindings,variant.bindings,?_,?_,?_,?_,?_,?_,cellMap,?_,?_⟩⟩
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
def EntryTransport : Prop :=
  ∀ a m, InputContract inlineProgram a m →
    ∃ c d, RootPre a c ∧ entryStart lexerS3 a m = .ok c ∧
      entryStart inlineProgram a m = .ok d ∧ c.state.mem = m ∧ d.state.mem = m ∧
      Nonempty (EntryPair LaserFragment.fn_935 inlineRoot (Public a) c d) ∧ S4Shape.Callee.PoolsReady inlineProgram a d

theorem entry_transport : EntryTransport := by
  intro a m contract
  have frozenContract : InputContract lexerS3 a m := by
    rw [← input_contract_eq]
    exact contract
  obtain ⟨c,startF,preparedF⟩ := S4Shape.V2.frozen_prepared a m
  obtain ⟨d,startV,preparedV⟩ := variant_prepared Stage.validated a m
  refine ⟨c,d,⟨rfl,m,frozenContract,startF⟩,startF,startV,preparedF.memory,preparedV.memory,
    prepared_pair preparedF preparedV,?_⟩
  simpa only [S4Shape.Callee.PoolsReady,S4Shape.V2.PoolsReady,constants_eq,S4Shape.V2.constants_eq] using prepared_pools preparedV frozenContract

#print axioms variant_prepared
#print axioms prepared_pair
#print axioms entry_transport
end SInline.EntryProof
