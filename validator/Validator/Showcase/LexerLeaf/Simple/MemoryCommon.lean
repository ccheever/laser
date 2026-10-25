import Validator.Showcase.LexerLeaf.Simple.Common
import Validator.Showcase.FragmentV1Rules.ByteRead

/-!+[inferred] Frozen-context instantiation of the generic read-only rules.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — source/pool footprints.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic

theorem effect_of_read (ready : FrameReady fn before) (frame : t.frame = before.frame)
    (callers : t.callers = before.callers)
    (h : ReadEffect (fn.params.flatMap paramNames) before.frame before.state t.state) :
    Effect fn before t (fun _ => False) := by
  have he := effect_of_local (t := {t with state := {t.state with accesses := before.state.accesses}})
    ready frame callers h.1
  refine ⟨he.1,he.2.1,he.2.2.1,he.2.2.2.1,he.2.2.2.2.1,he.2.2.2.2.2.1,
    he.2.2.2.2.2.2.1,he.2.2.2.2.2.2.2.1,?_⟩
  obtain ⟨delta,hd,hr⟩ := h.2
  refine ⟨delta,hd,?_⟩
  intro e he hw
  have hn := hr e he
  simp_all

theorem read_summary (a : EntryInput) (fn : Function) (before : Config)
    (context : Assertion) (env : Env) (vs : List Value)
    (lengths : Name → EvalM Value) (fetch : Fetch)
    (lookup : lexerS3.function fn.name = .ok fn)
    (lens : context before → ∀ n, Sound (lengths n) (FragmentV1.eval before.frame before.state (.len n)))
    (reads : context before → FetchSound lexerS3 a before.frame before.state.mem before.state.initialized fetch)
    (executed : context before → ∃ env', execWith (readAtom fn.locals (fn.params.flatMap paramNames) lengths fetch)
      fn.locals (fn.params.flatMap paramNames) lengths env fn.body = .ok (env',some vs)) :
    FunctionSummary lexerS3 a fn.name
      (fun t => Entry fn before t ∧ context t ∧ Inputs t env)
      (returns fun out t => out = vs ∧ Effect fn before t (fun _ => False)) := by
  intro fn' hfn
  rw [lookup] at hfn
  cases hfn
  apply Checked.triple
  intro c hc
  rcases hc with ⟨_,⟨rfl,ready⟩,hctx,inputs⟩
  obtain ⟨env',hexec⟩ := executed hctx
  obtain ⟨t,hpath,hframe,heffect,ha⟩ := execRead_sound lexerS3 a fn.body c
    ready.2.2.1 ready.2.2.2.1 (agrees_of_inputs inputs) (lens hctx) (reads hctx) hexec
  exact ⟨.returned,vs,t,hpath,rfl,
    effect_of_read ready hframe (segment_callers hpath.segment) heffect⟩

def sourceRegion (a : EntryInput) : Region := ⟨"b",.source,a.source,a.n+64,1,false⟩

theorem sourceRegion_member (a : EntryInput) : sourceRegion a ∈ entryRegions lexerS3 a := by
  exact List.mem_cons_self

theorem source_nowrap (h : Source a c) : (sourceRegion a).NoWrap :=
  (h.1.1.2.2.2.2.2.2.1 _ (sourceRegion_member a)).1

theorem source_initialized (h : Source a c) (i : Nat) (hi : i < a.n+64) :
    c.state.initialized (a.source + BitVec.ofNat 64 i) = true := by
  apply h.1.2.2.2
  apply List.any_eq_true.mpr
  refine ⟨sourceRegion a,sourceRegion_member a,?_⟩
  have hn : a.source.toNat+(a.n+64) ≤ 2^64 := source_nowrap h
  have hib : i < 2^64 := by omega
  have hab : a.source.toNat+i < 2^64 := by omega
  have ha : (a.source+BitVec.ofNat 64 i).toNat = a.source.toNat+i := by
    simp only [BitVec.toNat_add,BitVec.toNat_ofNat,Nat.mod_eq_of_lt hib,Nat.mod_eq_of_lt hab]
  simp only [sourceRegion,Bool.not_false,Bool.true_and,ha,decide_eq_true_eq,Bool.and_eq_true]
  constructor <;> omega

theorem source_fetch (h : Source a c) : FetchSound lexerS3 a c.frame c.state.mem c.state.initialized
    (byteFetch "b" a.source (a.n+64) c.state.mem) := by
  exact byteFetch_sound lexerS3 a c.frame c.state.mem c.state.initialized "b" (sourceRegion a)
    h.2 rfl (sourceRegion_member a) (source_nowrap h) (source_initialized h)

theorem source_of_read (h : Source a c) (frame : t.frame = c.frame)
    (effect : ReadEffect readonly c.frame c.state t.state) : Source a t := by
  have hm : t.state.mem = c.state.mem := effect.1.2.1
  have hi : t.state.initialized = c.state.initialized := effect.1.2.2.1
  simpa only [Source,Context,frame,hm,hi] using h

#print axioms source_fetch
end Validator.Showcase.FragmentV1.Lexer.Simple
