import S4Shape.V2.RootJoint.Entry

-- @ref LLP 0002.003#118-s4-the-route — project safety and immutable bytes from the same returned byte replay.
namespace S4Shape.V2.RootJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxRecDepth 32768
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

theorem root_writes_same (same : FragmentV1Machine.SameCaller lexerS3 af av mf mv) :
    rootWrites af = rootWrites av := by
  funext addr
  simp only [rootWrites,TokenRange,savedBase,same.2.1,same.2.2.1,same.2.2.2.1,same.2.2.2.2.1]

theorem writable_root_region (contract : InputContract lexerS3 a memory) (writes : rootWrites a addr) :
    ∃ r ∈ entryRegions lexerS3 a, r.writable = true ∧ r.Contains addr := by
  rcases writes with token | refusal | level | saved
  · refine ⟨RootSplit.Eof.tokenRegion a,RootSplit.Eof.token_member,rfl,?_⟩
    have capacity := contract.2.1
    simp only [TokenRange,ByteRange] at token
    change a.tokens.toNat ≤ addr.toNat ∧ addr.toNat < a.tokens.toNat+a.tokenCapacity*16
    constructor <;> omega
  · exact ⟨RootSplit.Eof.refusalRegion a,RootSplit.Eof.refusal_member,rfl,by
      simpa only [ByteRange,Nat.add_zero,Region.Contains,RootSplit.Eof.refusalRegion] using refusal⟩
  · refine ⟨RootSplit.Eof.levelRegion a,RootSplit.Eof.level_member,rfl,?_⟩
    obtain ⟨i,bound,range⟩ := level
    simp only [ByteRange] at range
    change a.scratch.toNat ≤ addr.toNat ∧ addr.toNat < a.scratch.toNat+5793*16
    constructor <;> omega
  · let r : Region := ⟨"saved",.saved,savedBase a,5793*16,8,true⟩
    refine ⟨r,?_,rfl,?_⟩
    · simp [r,savedBase,entryRegions]
      exact Or.inl ⟨rfl,rfl,rfl⟩
    · obtain ⟨i,bound,range⟩ := saved
      simp only [ByteRange] at range
      change (savedBase a).toNat ≤ addr.toNat ∧ addr.toNat < (savedBase a).toNat+5793*16
      constructor <;> omega

theorem immutable_of_bytes (contract : InputContract shapeProgram a memory)
    (bytes : ByteEffect (rootWrites a) before after) :
    ImmutablePreserved shapeProgram a before.mem after.mem := by
  have input : InputContract lexerS3 a memory := by rw [← input_contract_eq]; exact contract
  intro q member readonly addr inside
  apply (bytes.1 addr _).1
  intro wrote
  obtain ⟨r,region,writable,contains⟩ := writable_root_region input wrote
  have different : r ≠ q := by intro equal; rw [equal,readonly] at writable; cases writable
  rw [regions_eq] at member
  have disjoint : r.Disjoint q := by
    rcases input.2.2.2.2.2.2.2.1 r region q member different with separate | overlap | overlap
    · exact separate
    · have impossible := overlap.2.2.2.1
      rw [writable] at impossible
      cases impossible
    · have impossible := overlap.2.2.2.2.1
      rw [writable] at impossible
      cases impossible
  simp only [Region.Contains] at contains inside
  simp only [Region.Disjoint] at disjoint
  rcases disjoint with left | right <;> omega

theorem returned_safe (bodies : Authority.BodiesSafe p) (invariant : Authority.Invariant p a c)
    (executed : run p fuel c = result) (returned : result.outcome = .returned values) :
    AccessSafe p a fuel c := by
  obtain ⟨count,last,bound,path,halt,state,_⟩ := RootMemory.returned_path executed returned
  have safety := (Authority.steps bodies path invariant).1
  have lastSafe : SafeTransition p a last.state result.config.state := Or.inl (congrArg State.accesses state)
  have safeAll : AccessSafe p a (count+1) c := access_safe_append path safety (by
    simp only [AccessSafe,halt]
    exact lastSafe)
  have finished : run p (count+1) c = result := by
    rw [path.run_eq 1]
    simp only [run,halt]
    cases result
    simp_all
  exact RootProgress.access_safe_of_completed p a (count+1) fuel c safeAll (by
    rw [finished,returned]
    intro impossible
    cases impossible)

#print axioms immutable_of_bytes
#print axioms returned_safe
end S4Shape.V2.RootJoint
