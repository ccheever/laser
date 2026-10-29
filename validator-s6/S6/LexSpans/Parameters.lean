import S6.LexSpans.Entry
import S6.LexSpans.LevelMemory
import S6.ScanLine.LocalEffect

/-!
[inferred] Root parameters are preserved by fresh bindings, field writes and
scratch stores. Unrelated inherited loans and readonly names remain arbitrary.
-- @ref LLP 0002.003.001#8-the-s6-pilot — carry actual root argument permissions through the source loop.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

structure Parameters (a : EntryInput) (s : Scope) : Prop where
  source : machineRead s.context s.loans "b" = .ok (.buffer (sourceBuffer a))
  tokens : machineRead s.context s.loans "toks" = .ok (.buffer (Simple.tokenBuffer a))
  refs : machineRead s.context s.loans "refs" = .ok (.buffer (refusalBuffer a))
  levels : machineRead s.context s.loans "levels" = .ok (.buffer (levelBuffer a))
  saved : machineRead s.context s.loans "saved" = .ok (.buffer (savedBuffer a))
  n : machineRead s.context s.loans "n" = .ok (Val.nat .size a.n)
  cap : machineRead s.context s.loans "tok_cap" = .ok (Val.nat .size a.tokenCapacity)
  locals : Joint.Entry.localsAvailable lexSpans s
  free : s.context.reservations.any (fun r => r.1 == "toks") = false

def parameterNames : List String := ["b","toks","refs","levels","saved","n","tok_cap"]

theorem Parameters.of_entry (entry : LexSpansEntry a c s) : Parameters a s := by
  obtain ⟨_,_,source,tokens,refs,levels,saved,n,cap,locals,free,_⟩ := entry
  exact ⟨source,tokens,refs,levels,saved,n,cap,locals,free⟩

theorem Parameters.local (params : Parameters a s) (effect : LocalEffect writes s t)
    (different : ∀ name ∈ parameterNames, name ∉ writes) : Parameters a t := by
  refine ⟨(effect.machineRead (different _ (by decide))).trans params.source,
    (effect.machineRead (different _ (by decide))).trans params.tokens,
    (effect.machineRead (different _ (by decide))).trans params.refs,
    (effect.machineRead (different _ (by decide))).trans params.levels,
    (effect.machineRead (different _ (by decide))).trans params.saved,
    (effect.machineRead (different _ (by decide))).trans params.n,
    (effect.machineRead (different _ (by decide))).trans params.cap,?_,?_⟩
  · intro name member
    simpa only [effect.loans] using params.locals name member
  · simpa only [effect.reservations] using params.free

theorem Parameters.bind (params : Parameters a s) (fresh : name ∉ parameterNames) :
    Parameters a (bind s name mutable_ value) := by
  apply params.local (writes := [name]) (LocalEffect.bind (by simp))
  intro other member
  simp only [List.mem_singleton]
  exact fun same => fresh (same ▸ member)

theorem Parameters.store (params : Parameters a s) : Parameters a (storeField s addr fld value) :=
  ⟨params.source,params.tokens,params.refs,params.levels,params.saved,params.n,params.cap,params.locals,params.free⟩

#print axioms Parameters.of_entry
#print axioms Parameters.local
end S6.LexSpans
