import S6.LexSpans.Entry
import Validator.Showcase.LexerCore.RootSnapshot.ManualExec
import Validator.Showcase.LexerCore.RootStructural.TokenPreservation

/-! [inferred] Expose the exact all-address heap projections of the checked manual recovery newline.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain committed-prefix validity through the actual manual stores.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic RootSplit RootSplit.Snapshot RootSplit.Structural
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem manual_exact (a : EntryInput) (c : Config) (s : LexState) (count paid : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid)
    (positive : 0 < s.ntok) (credit : Credit a s.ntok 1) :
    ∃ t, Checked lexerS3 a manualNewline c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (TokenRange a s.ntok 1) ∧
      Current a t {s with ntok := s.ntok+1} count ∧ IndentStack a t a.scratch count paid ∧
      Keeps manualKeep c t ∧
      t.state.mem = (manualModel a c.state s.ntok (readToken c.state.mem a.tokens (s.ntok-1))).mem ∧
      t.state.initialized = (manualModel a c.state s.ntok (readToken c.state.mem a.tokens (s.ntok-1))).initialized := by
  have live := current.2.1
  have buffers := current.1
  have tokens := root_tokens buffers
  have hn : a.n ≤ 16777214 := buffers.1.1.1
  have cap : a.tokenCapacity < 9007199254740992 := buffers.1.1.2.2.1
  have inside : s.ntok < a.tokenCapacity := by rcases credit with ⟨h1,h2⟩; omega
  have oldPrefix := current.2.2.2.2.2.1
  let last := readToken c.state.mem a.tokens (s.ntok-1)
  have valid : TokenValid a last := oldPrefix.2.2 (s.ntok-1) (by omega)
  have bounds := newline_column_bounds valid
  have initialized : ∀ off ∈ [0,4,8,12], initializedRange c.state (Simple.tokenAddress a (s.ntok-1) off) 4 = true := by
    intro off member
    have offBound : off ≤ 12 := by simp only [List.mem_cons,List.not_mem_nil,or_false] at member; omega
    apply List.all_eq_true.mpr
    intro j hj
    have jBound := List.mem_range.mp hj
    have address : Simple.tokenAddress a (s.ntok-1) off+BitVec.ofNat 64 j =
        a.tokens+BitVec.ofNat 64 (16*(s.ntok-1)+(off+j)) := by
      rw [Simple.token_address_offset,Simple.token_address_base]
      simp only [BitVec.ofNat_add,BitVec.add_assoc]
    rw [address]
    simpa only [Nat.zero_add] using oldPrefix.2.1 (16*(s.ntok-1)+(off+j)) (by omega)
  have fields := token_field_reads a c.state (s.ntok-1)
  have repr : tokenFields last.start.toNat last.finish.toNat last.line.toNat last.colKind.toNat = last := by
    simp only [tokenFields,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  have run := manual_exec a c.state s.ntok last.start.toNat last.finish.toNat last.line.toNat last.colKind.toNat
    hn positive inside cap valid.1 valid.2.1 valid.2.2.1 last.colKind.isLt valid.2.2.2.2.1
    (by simpa only [newlineColumn] using bounds.2.1) initialized
    (by simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq,last] using fields.1)
    (by simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq,last] using fields.2.1)
    (by simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq,last] using fields.2.2.1)
    (by simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq,last] using fields.2.2.2)
  rw [repr] at run
  have inputs : Inputs c [("s@5117.ntok",u64 s.ntok)] := by
    intro nv hm
    have eq := List.mem_singleton.mp hm
    subst nv
    exact current.2.2.2.2.1 _ (by simp [LexState.values])
  have agree : Symbolic.Agrees c.frame c.state [("s@5117.ntok",u64 s.ntok)] := by
    simpa only [Symbolic.Agrees,Symbolic.read,CoreRules.Symbolic.Agrees,CoreRules.Symbolic.read] using agrees_of_inputs inputs
  obtain ⟨t,checked,frame,rel,agrees⟩ := execReadStores_sound lexerS3 a c (Simple.tokenLookup a)
    (Simple.token_lookup_sound tokens) c live.shape live.distinct agree (storeRelation_refl c manualKeep)
    (Simple.token_lengths tokens) run
  have subset : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames, name ∈ manualKeep := by
    simp [LaserFragment.fn_935,paramNames,manualKeep,keep,stateKeep,LexState.names]
  have rel' : StoreRelation c (LaserFragment.fn_935.params.flatMap paramNames) t.frame t.state (manualModel a c.state s.ntok last) := by
    refine ⟨rel.1,?_,rel.2.2⟩
    have localEffect := rel.2.1
    exact ⟨localEffect.1,localEffect.2.1,localEffect.2.2.1,localEffect.2.2.2.1,
      localEffect.2.2.2.2.1,fun name member => localEffect.2.2.2.2.2 name (subset name member)⟩
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have byte := manualModel_effect tokens c.state s.ntok inside (last := last)
  have effect := effect_of_storeRelation live frame callers rel' byte
  have keeps : Keeps manualKeep c t := by
    intro name member
    simpa only [Frame.read,frame] using rel.2.1.2.2.2.2.2 name member
  let modelConfig := {c with state := manualModel a c.state s.ntok last}
  have keptPrefix : TokenPrefix a modelConfig s.ntok := Simple.tokenPrefix_preserved
    (Simple.token_nowrap tokens) inside (by omega) oldPrefix byte
  have newPrefix : TokenPrefix a modelConfig (s.ntok+1) := Simple.tokenPrefix_extend keptPrefix (by omega)
    (manualModel_initialized tokens c.state s.ntok inside)
    (by rw [manualModel_read tokens c.state s.ntok inside]; exact recovered_token_valid hn valid)
  have tokPrefix : TokenPrefix a t (s.ntok+1) := by
    simpa only [TokenPrefix,Initialized,modelConfig,rel.2.2.1,rel.2.2.2.1] using newPrefix
  have ntokRead : t.frame.read t.state "s@5117.ntok" = .ok (u64 (s.ntok+1)) :=
    agrees _ _ (by simp [manualAfter,Symbolic.read,Option.toExcept])
  have afterInputs : Inputs t (({s with ntok := s.ntok+1} : LexState).values "s@5117"++
      [("count@5214",u64 count),("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)]) := by
    intro nv hm
    simp only [LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | (rfl | rfl | rfl)
    · exact ntokRead
    all_goals
      rw [keeps _ (by simp [manualKeep,keep,stateKeep,LexState.names])]
      exact current.2.2.2.2.1 _ (by simp [LexState.values])
  refine ⟨t,?_,effect,?_,stack_after_token buffers effect tokPrefix.1 stack,keeps,rel.2.2.1,rel.2.2.2.1⟩
  · rw [manual_code]
    exact checked
  · exact ⟨root_buffers_after buffers effect.1 effect.2.2.2.2.2.1 checked.immutable,
      Split.live_after live effect,callers.trans current.2.2.1,⟨tokPrefix.1,current.2.2.2.1.2⟩,
      afterInputs,tokPrefix,refusalPrefix_after_token buffers effect tokPrefix.1 current.2.2.2.2.2.2⟩

#print axioms manual_exact
end S6.LexSpans
