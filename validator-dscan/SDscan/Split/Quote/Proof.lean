import SDscan.Split.Quote.BranchFetch
import SDscan.Split.Quote.SourceImage
import SDscan.Split.Quote.Recovery
import SDscan.Split.Quote.Hit
import SDscan.Split.Quote.DeadFacts
import SDscan.Split.Quote.ReadSites.Theorem
import SDscan.Split.Quote.CommonReadObstacle
import SDscan.Split.Quote.CommonStoreObstacle
import SDscan.Split.Quote.Baseline.Entry
import SDscan.Split.Quote.WrittenCommon
import SDscan.Split.Quote.PaddingObstacle

/-! [observed] Closed local and whole-run conditional certificates. The
remaining premises are contextual public-memory provenance. No declaration
named SDscan.Split.Quote.proof is asserted here.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — all local execution clauses share one actual final-state witness.
-/
namespace SDscan.Split.Quote
open Validator Showcase Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option autoImplicit false
set_option backward.isDefEq.respectTransparency false

structure ClassifierCertificate (a : EntryInput) (initial : FragmentV1Machine.State) where
  final : FragmentV1Machine.State
  ran : FragmentV1Machine.run 9 initial = some final
  decoded : Word.Decodes classify initial
  safe : Word.Safe classify initial
  inCode : Word.InCode (after 2).toArtifact classify initial
  dataSafe : DataSafe a 9 initial
  stack : SPConstant 9 initial
  reserved : ReservedConstant 9 initial
  immutable : Immutable initial final
  memory : final.machine.mem = initial.machine.mem
  initialized : final.initialized = initial.initialized
  abi : ABIFrame initial.machine final.machine
  result : final.machine.x 0 = mask (initial.machine.mem.readLE (initial.machine.x 1+initial.machine.x 11) 16)
  pc : final.machine.pc = initial.entry.input.imageBase+BitVec.ofNat 64 (4*4407)

 theorem classifier_encoded (run : Run 2) (head : List Arm64.Instr)
    (headSafe : Word.Safe head run.target)
    (pc : (Word.execute head run.target).machine.pc =
      (Word.execute head run.target).entry.input.imageBase+BitVec.ofNat 64 (4*4398))
    (source : (Word.execute head run.target).machine.x 1 = run.a.source)
    (cursor : ((Word.execute head run.target).machine.x 11).toNat ≤ run.a.n)
    (quote : (Word.execute head run.target).machine.v 1 = splat 34)
    (escape : (Word.execute head run.target).machine.v 2 = splat 92)
    (lf : (Word.execute head run.target).machine.v 3 = splat 10) :
    Nonempty (ClassifierCertificate run.a (Word.execute head run.target)) := by
  let initial := Word.execute head run.target
  have runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) initial := by
    apply runtime_execute (after 2) head run.target _ headSafe
    exact SClean.ExecutablePath.Runtime.entry lexerS3 (after 2) run.a run.target
      (SPromote.ContractMemory.machine run.a run.memory run.target run.contract run.machine) run.entry
  have permission := quote_qread run head source cursor
  have safe := classify_safe initial permission
  have fetched := classify_fetched initial runtime pc permission
  have length : classify.length = 9 := by decide +kernel
  have reserved : ∀ instruction ∈ classify, ReservedInstruction instruction := by
    intro instruction member
    change instruction ∈ [4398,4399,4400,4401,4402,4403,4404,4405,4406].map vector at member
    obtain ⟨i,indexMember,rfl⟩ := List.mem_map.mp member
    have check : [4398,4399,4400,4401,4402,4403,4404,4405,4406].all
        (fun j => decide (4392 ≤ j ∧ j < 4423)) = true := by decide +kernel
    have bound := of_decide_eq_true (List.all_eq_true.mp check i indexMember)
    exact vector_reserved i bound.1 bound.2
  have readOnly : ∀ instruction ∈ classify, Quote.readOnly instruction = true := by
    have check : classify.all Quote.readOnly = true := by decide +kernel
    exact List.all_eq_true.mp check
  have framed := classify_frame initial.machine
  have entry : initial.entry.input = run.a := by
    rw [Word.execute_entry,run.entry.canonical]
    rfl
  let final := Word.execute classify initial
  have abi : ABIFrame initial.machine final.machine := by
    change ABIFrame initial.machine (Lower.execList classify initial.machine)
    refine ⟨framed.2.2.1,framed.2.2.2.2.1 30 (by decide) (by decide),
      framed.2.2.2.2.1 18 (by decide) (by decide),?_,?_⟩
    · intro r lo hi
      apply framed.2.2.2.2.1 r
      all_goals simp only [ne_eq,Fin.ext_iff]; omega
    · intro r lo hi
      apply framed.2.2.2.2.2 r
      all_goals simp only [ne_eq,Fin.ext_iff]; omega
  refine ⟨⟨final,?_,fetched.1,safe,fetched.2,?_,?_,?_,Word.execute_immutable classify initial runtime.compatible safe,
    framed.1,(readOnly_execute classify readOnly initial).2,abi,classify_mask initial.machine quote escape lf,?_⟩⟩
  · simpa only [length] using Word.run_of_decodes classify initial fetched.1
  · simpa only [length] using Word.dataSafe classify initial entry fetched.1 safe
  · simpa only [length] using Word.spConstant classify initial fetched.1 reserved
  · simpa only [length] using Word.reservedConstant classify initial fetched.1 reserved
  · change (Lower.execList classify initial.machine).pc = _
    rw [framed.2.2.2.1,pc]
    bv_omega

/-- [observed] Complete transfer after the two remaining source memory
invariants are supplied. This is not the requested closed `Quote.proof`. -/
theorem proof_of_memory
    (reads : ∀ run : Run 2, ReadSites.RemainingReads run)
    (stores : ∀ run : Run 2, MemoryPremises.Stores run) : QuoteRow :=
  ReadSites.quoteRow_of_remaining reads stores

#print axioms proof_of_memory

#print axioms classifier_encoded
end SDscan.Split.Quote
