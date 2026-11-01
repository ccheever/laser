import Layout.Dscan.Slices
import SDscan.Split.Bridge.Headline

/-! [observed] Conditional assembly only. Old finite execution is the progress
measure; target instruction counts are independently accumulated. The open
slices are the only hypotheses and no slice is proved in this module.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — all completion conjuncts use the same actual target instruction list.
-/
namespace Layout.Dscan
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false

theorem Segment.nil (c : Candidate) (s : MState) : Segment c [] s :=
  ⟨trivial,trivial,trivial,by intro i h; cases h⟩

theorem Segment.append {c : Candidate} {left right : List Instr} {s : MState}
    (a : Segment c left s) (b : Segment c right (Word.execute left s)) :
    Segment c (left++right) s := by
  exact ⟨(Word.decodes_append ..).mpr ⟨a.decoded,b.decoded⟩,
    (Word.safe_append ..).mpr ⟨a.safe,b.safe⟩,
    (Word.inCode_append ..).mpr ⟨a.inCode,b.inCode⟩,
    fun i h => (List.mem_append.mp h).elim (a.reserved i) (b.reserved i)⟩

theorem accessPolicy_of_slices (slices : Slices) (c : Candidate) (checked : check c = true)
    (e : Entry c) (p : Pairing e) (run : OldExecution p) (typing : Typing run) :
    AccessPolicy run typing := by
  intro k hk s i reached decoded
  cases frame : directFrame i with
  | false =>
    cases store : isStore i with
    | false => exact slices.indirectReads c checked e p run typing k hk s i reached decoded frame store
    | true => exact slices.indirectStores c checked e p run typing k hk s i reached decoded frame store
  | true => exact slices.frame c checked e p run typing k hk s i reached decoded frame

theorem advance_of_slices (slices : Slices) (c : Candidate) (checked : check c = true)
    (e : Entry c) (p : Pairing e) (run : OldExecution p) (typing : Typing run)
    (policy : AccessPolicy run typing) (k : Nat) (s t s' : MState)
    (before : k < run.fuel) (related : Related run typing k s t)
    (stepped : FragmentV1Machine.step s = some s') : Advance run typing k s' t := by
  cases decoded : decode (s.machine.mem.readLE s.machine.pc 4) with
  | none => simp [FragmentV1Machine.step,Arm64.step,decoded] at stepped
  | some i =>
    cases kind : stepClass i with
    | data => exact slices.data slices.adapters c checked e p run typing policy k s t s' i before related decoded stepped kind
    | address => exact slices.address slices.adapters c checked e p run typing policy k s t s' i before related decoded stepped kind
    | flow => exact slices.flow slices.adapters c checked e p run typing policy k s t s' i before related decoded stepped kind
    | link => exact slices.link slices.adapters c checked e p run typing policy k s t s' i before related decoded stepped kind

/-- Finite old fuel makes deleted-jump cycles irrelevant to this terminating
forward theorem. The bound also accounts for inserted fallthrough/RET jumps. -/
theorem replay (slices : Slices) (c : Candidate) (checked : check c = true)
    (e : Entry c) (p : Pairing e) (run : OldExecution p) (typing : Typing run)
    (policy : AccessPolicy run typing) (n k : Nat) (s t final : MState)
    (bound : k+n ≤ run.fuel) (related : Related run typing k s t)
    (ran : FragmentV1Machine.run n s = some final) :
    ∃ code : List Instr, code.length ≤ 2*n ∧ Segment c code t ∧
      Related run typing (k+n) final (Word.execute code t) := by
  induction n generalizing k s t with
  | zero =>
    have equal : s = final := Option.some.inj ran
    subst final
    exact ⟨[],by simp,Segment.nil c t,by simpa only [Nat.add_zero,Word.execute] using related⟩
  | succ n ih =>
    cases stepped : FragmentV1Machine.step s with
    | none => simp [FragmentV1Machine.run,stepped] at ran
    | some next =>
      obtain ⟨head,small,headPath,after⟩ := advance_of_slices slices c checked e p run typing policy
        k s t next (by omega) related stepped
      have tail : FragmentV1Machine.run n next = some final := by
        simpa [FragmentV1Machine.run,stepped] using ran
      obtain ⟨rest,short,restPath,finished⟩ := ih (k+1) next (Word.execute head t)
        (by omega) after tail
      refine ⟨head++rest,by simp only [List.length_append]; omega,
        headPath.append restPath,?_⟩
      simpa only [Word.execute_append,Nat.add_assoc,Nat.add_left_comm,Nat.add_comm] using finished

/-- Closed dscan refinement supplies the actual old completion and its
source observation. Endpoint refinement alone does not supply Typing/policy. -/
theorem old_execution {c : Candidate} {e : Entry c} (p : Pairing e) :
    ∃ run : OldExecution p, ∃ ir, entryStart lexerS3 p.a p.memory = .ok ir ∧
      Composition.SourceResult lexerS3 p.a ir run.observation := by
  obtain ⟨ir,start,point,abi⟩ := SDscan.Split.Bridge.lexer_dscan_refines.2.2.2
    p.a p.memory p.initial p.contract p.machine p.artifact
  obtain ⟨_extent,_placed,irFuel,fuel,result,final,o,hr,ho,ran,normal,observed,
    sourceSafe,sourceImmutable,data,fetch,external,stack,link,immutable⟩ := point
  let run : OldExecution p := ⟨o,fuel,final,ran,normal,observed,data,fetch,external,
    stack,link,immutable,(abi fuel final ran external).1,(abi fuel final ran external).2⟩
  exact ⟨run,ir,start,irFuel,result,hr,ho,sourceSafe,sourceImmutable⟩

theorem headline_of_slices (slices : Slices) : Headline := by
  intro c checked
  rw [Candidate.toArtifact]
  apply Composition.of_completions lexerS3 c.artifact
    SDscan.Split.Bridge.lexer_dscan_refines.1 (slices.metadata c checked)
    (universal_coverage _ (slices.metadata c checked))
  intro a memory initial contract machine artifact
  let e : Entry c := ⟨a,memory,initial,contract,machine,artifact⟩
  obtain ⟨p⟩ := slices.entry c checked e
  obtain ⟨run,ir,start,source⟩ := old_execution p
  obtain ⟨typing⟩ := slices.typing c checked e p run
  have policy := accessPolicy_of_slices slices c checked e p run typing
  obtain ⟨code,_count,path,related⟩ := replay slices c checked e p run typing policy
    run.fuel 0 p.initial e.initial run.final (by omega)
    (slices.initial c checked e p run typing) run.ran
  simp only [Nat.zero_add] at related
  have endpoint := slices.endpoint c checked e p run typing (Word.execute code e.initial) related
  have regions : Word.CompatibleRegions e.initial := by
    rw [Word.CompatibleRegions,e.artifact.canonical]
    exact e.contract.2.2.2.2.2.2.2.1
  have returned : (Word.execute code e.initial).machine.pc = e.initial.entry.machine.x 30 := by
    have h := related.returned rfl
    rw [e.artifact.canonical] at h ⊢
    exact h
  have complete := Word.completion_of_path c.image e.a e.initial code run.observation
    path.decoded path.safe (by simpa only [Candidate.toArtifact] using path.inCode)
    path.reserved regions (by rw [e.artifact.canonical]; rfl)
    returned (by rw [e.artifact.canonical]; exact e.artifact.returnAligned)
    (by rw [e.artifact.canonical]; exact e.artifact.returnOutside) endpoint.1 endpoint.2
  obtain ⟨ir',start',source'⟩ := slices.source c checked e p ir run.observation start source
  have snapshot : e.initial.entry.machine = e.initial.machine := by
    rw [e.artifact.canonical]
    rfl
  obtain ⟨fuel,final,ran,normal,observed,data,fetch,external,stack,link,immutable,abi,reserved⟩ := complete
  rw [snapshot] at link abi
  exact ⟨ir',run.observation,start',source',fuel,final,ran,normal,observed,data,fetch,
    external,stack,link,immutable,abi,reserved⟩

theorem lexer_layout_refines_of_instance (slices : Slices)
    (words : Array (BitVec 32)) (map : Layout.Certificate)
    (instanceChecked : InstanceStatement words map) :
    Refines lexerS3 (Candidate.image ⟨words,map⟩).toArtifact :=
  headline_of_slices slices ⟨words,map⟩ instanceChecked

#print axioms accessPolicy_of_slices
#print axioms advance_of_slices
#print axioms replay
#print axioms old_execution
#print axioms headline_of_slices
#print axioms lexer_layout_refines_of_instance
end Layout.Dscan
