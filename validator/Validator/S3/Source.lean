import Validator.Showcase.LexerCore.Composition
import Validator.Showcase.LexerCore.Helpers

/-!
[inferred] Close root admission and observation from the existing entry contract.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — no source-execution hypothesis at the headline boundary.
-/
namespace Validator.S3
open Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open RootSplit.Init Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

theorem entry_start (a : EntryInput) (m : Mem) :
    entryStart lexerS3 a m = .ok (RootSplit.Init.config a m) := by
  let c := RootSplit.Init.config a m
  have alloc := allocate_frame_eq fn ({ mem := m, initialized := entryInitialized lexerS3 a } : State)
    (by decide) (by decide) (by decide)
  rw [allocation] at alloc
  unfold entryStart startChecked
  rw [lexerS3_programContract.1]
  simp only [Bind.bind, Except.bind]
  change start lexerS3 "lex_spans" [("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)]
    (entryBuffers lexerS3 a) m (entryInitialized lexerS3 a) = .ok c
  unfold start
  have lookup : lexerS3.function "lex_spans" = .ok fn := rfl
  rw [lookup]
  simp only [Bind.bind, Except.bind]
  have distinctBuffers : distinct ((entryBuffers lexerS3 a).map (·.name)) = true := by
    have constants : lexerS3.constants = [LaserFragment.program.constants[0]] := rfl
    have poolName : LaserFragment.program.constants[0].name = "$threshold" := rfl
    cases found : a.pools.find? (·.name == "$threshold") <;>
      simp only [entryBuffers, poolRegions, constants, List.filterMap_cons,
        List.filterMap_nil, poolName, found, Option.map_none, Option.map_some] <;> rfl
  rw [distinctBuffers]
  rw [alloc]
  have hn : (frame a).binding "n@4773" = .ok ⟨fn.locals[0],0,0⟩ := rfl
  have hc : (frame a).binding "tok_cap@4807" = .ok ⟨fn.locals[1],1,1⟩ := rfl
  change (do
    let s ← ([("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)] : List (Name × Value)).foldlM
      (fun s (n,v) => (frame a).write s n v)
      ({ mem := m, initialized := entryInitialized lexerS3 a, nextCell := fn.locals.length } : State)
    for param in fn.params do
      match param with
      | .value n => discard ((frame a).read s n)
      | .inout ns => for n in ns do discard ((frame a).read s n)
      | .buffer spec =>
        let b ← (frame a).buffer spec.name
        if b.layout != spec.layout || b.writable != spec.writable then throw "entry buffer mode/layout"
    pure ({ state := s, frame := frame a, todo := [.stmt fn.body] } : Config)) = .ok c
  have params : fn.params = [.buffer ⟨"b","u8",false⟩,.value "n@4773",
      .buffer ⟨"toks","Token",true⟩,.value "tok_cap@4807",
      .buffer ⟨"refs","Refusal",true⟩,.buffer ⟨"levels","Level",true⟩,
      .buffer ⟨"saved","Level",true⟩] := rfl
  have bn : (frame a).buffer "b" = .ok ⟨"b","b",.source,a.source,a.n+64,"u8",false⟩ := rfl
  have bt : (frame a).buffer "toks" = .ok ⟨"toks","toks",.tokens,a.tokens,a.tokenCapacity,"Token",true⟩ := rfl
  have br : (frame a).buffer "refs" = .ok ⟨"refs","refs",.refusals,a.refusals,20,"Refusal",true⟩ := rfl
  have bl : (frame a).buffer "levels" = .ok ⟨"levels","levels",.levels,a.scratch,5793,"Level",true⟩ := rfl
  have bs : (frame a).buffer "saved" = .ok ⟨"saved","saved",.saved,savedBase a,5793,"Level",true⟩ := rfl
  simp only [List.foldlM,Frame.write,hn,hc,Ty.accepts,u64,Width.bits,
    Bind.bind,Except.bind,Pure.pure,Except.pure,params,List.forIn_cons,List.forIn_nil,
    bn,bt,br,bl,bs,
    Frame.read,State.setCell]
  rfl

/-- The IR root returns an initialized checked observation on every contractual entry. -/
theorem source_completion (a : EntryInput) (m : Mem) (hc : InputContract lexerS3 a m) :
    ∃ ir fuel result observation,
      entryStart lexerS3 a m = .ok ir ∧ run lexerS3 fuel ir = result ∧
      observeResult a result = some observation ∧ AccessSafe lexerS3 a fuel ir ∧
      ImmutablePreserved lexerS3 a ir.state.mem result.config.state.mem := by
  let ir := RootSplit.Init.config a m
  have start := entry_start a m
  have root := lex_spans_summary a (helper_summaries a) ir ir
    ⟨rfl, rfl, rfl, m, hc, start⟩
  obtain ⟨fuel, result, hr, hpost, hs, hi⟩ := root
  cases hout : result.outcome with
  | returned vs =>
    have returned : RootReturned a ir vs result.config := by
      simpa only [Hoare.Posts.outcome, hout, returns] using hpost
    obtain ⟨s, count, ntok, consumed, resources, _, values, bound, consumedBound,
      _, checked, _⟩ := returned
    have hn : a.n ≤ 16777214 := hc.1
    have nr : s.nref ≤ 20 := resources.2.1.2.1
    have ntok64 : ntok < 2^64 := by omega
    have nref64 : s.nref < 2^64 := by omega
    have consumed64 : consumed < 2^64 := by omega
    refine ⟨ir, fuel, result, observe a result.config.state.mem ntok s.nref consumed,
      start, hr, ?_, hs, hi⟩
    simp only [observeResult, hout, values, u64]
    change observeChecked a result.config.state.mem result.config.state.initialized
      (BitVec.ofNat 64 ntok).toNat (BitVec.ofNat 64 s.nref).toNat
      (BitVec.ofNat 64 consumed).toNat = _
    rw [BitVec.toNat_ofNat, BitVec.toNat_ofNat, BitVec.toNat_ofNat,
      Nat.mod_eq_of_lt ntok64, Nat.mod_eq_of_lt nref64, Nat.mod_eq_of_lt consumed64]
    exact checked
  | normal => simp [Hoare.Posts.outcome, hout, returns] at hpost
  | guardFailure _ _ => simp [Hoare.Posts.outcome, hout] at hpost
  | annotationFailure _ _ => simp [Hoare.Posts.outcome, hout] at hpost
  | malformed _ => simp [Hoare.Posts.outcome, hout] at hpost
  | exhausted => simp [Hoare.Posts.outcome, hout] at hpost

end Validator.S3
