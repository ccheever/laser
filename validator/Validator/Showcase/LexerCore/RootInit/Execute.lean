import Validator.Showcase.LexerCore.RootInit.Scalar
import Validator.Showcase.LexerCore.RootInit.LevelModel
import Validator.Showcase.LexerCore.MemoryFacts
import Validator.Showcase.LexerCore.Effects

/-!
[inferred] Finite initialization segments retain the exact task continuation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — scalar and byte effects compose at the root.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Init
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

theorem lengths_sound (h : RootBuffers a c) (name : Name) :
    Symbolic.Sound (lengths a name) (FragmentV1.eval c.frame c.state (.len name)) := by
  intro v hv
  have n64 : a.n+64 < 2^64 := by have := h.1.1.1; change a.n ≤ 16777214 at this; omega
  have cap64 : a.tokenCapacity < 2^64 := by have := h.1.1.2.2.1; omega
  have one : ∀ name len layout writable region base,
      c.frame.buffer name = .ok ⟨name,name,region,base,len,layout,writable⟩ → len < 2^64 →
      FragmentV1.eval c.frame c.state (.len name) = .ok (u64 len) := by
    intro name len layout writable region base hb bound
    simp [FragmentV1.eval,hb,bound,u64,Bind.bind,Except.bind,Pure.pure,Except.pure]
  unfold lengths at hv
  split at hv
  · next eq =>
      subst name; cases hv
      apply one "b" _ "u8" false .source a.source (by simp only [Frame.buffer,h.2,entryBuffers]; rfl) n64
  · split at hv
    · next eq =>
        subst name; cases hv
        apply one "toks" _ "Token" true .tokens a.tokens (by simp only [Frame.buffer,h.2,entryBuffers]; rfl) cap64
    · split at hv
      · next eq =>
          subst name; cases hv
          apply one "refs" _ "Refusal" true .refusals a.refusals (by simp only [Frame.buffer,h.2,entryBuffers]; rfl) (by decide)
      · split at hv
        · next eq =>
            cases hv
            rcases eq with rfl | rfl
            · apply one "levels" _ "Level" true .levels a.scratch (level_buffer h) (by decide)
            · apply one "saved" _ "Level" true .saved (savedBase a) (by simp only [Frame.buffer,h.2,entryBuffers]; rfl) (by decide)
        · contradiction

def storesEnv (a : EntryInput) : Symbolic.Env :=
  [("$assignmentRhs44",.bool true),("$index43",u64 0),("$assignmentRhs42",u64 0)] ++ resultEnv a

theorem stores_run (a : EntryInput) (s : State) :
    Hoare.Symbolic.execTracked (Hoare.storeAtom (levelLookup a) (lengths a)) fn.locals
      (fn.params.flatMap paramNames) (lengths a) (resultEnv a,s) stores =
        .ok ((storesEnv a,model a s),none) := by rfl

def zero : LexState := ⟨0,0,0,0,0,0,0,0⟩
def headerEnv (a : EntryInput) : Symbolic.Env :=
  [("consumed@5293",u64 a.n),("$initializer45",u64 a.n)] ++ storesEnv a

theorem consumed_run (a : EntryInput) :
    Symbolic.exec fn.locals (fn.params.flatMap paramNames) (lengths a) (storesEnv a) consumed =
      .ok (headerEnv a,none) := by rfl

theorem header_reads (agree : Symbolic.Agrees c.frame c.state (headerEnv a)) :
    Inputs c (zero.values "s@5117" ++ [("count@5214",u64 1)]) ∧
    Inputs c [("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity),("consumed@5293",u64 a.n)] := by
  constructor <;> apply inputs_of_agrees agree
  all_goals simp [headerEnv,storesEnv,resultEnv,zero,LexState.values,Symbolic.read,List.find?,Option.toExcept]

 theorem store_effect (live : LiveFrame fn c) (callers : t.callers = c.callers)
    (rel : Hoare.StoreRelation c (fn.params.flatMap paramNames) t.frame t.state modelState)
    (bytes : Hoare.ByteEffect (rootWrites a) c.state modelState) :
    Effect fn c t (rootWrites a) := by
  have localEff : LocalEffect c.frame (fn.params.flatMap paramNames) c.state
      {t.state with mem := c.state.mem, initialized := c.state.initialized, accesses := c.state.accesses} := by
    simpa only [Hoare.LocalEffect,LocalEffect,rel.1] using rel.2.1
  have he := effect_of_local
    (after := {t with state := {t.state with mem := c.state.mem, initialized := c.state.initialized,accesses := c.state.accesses}})
    live rel.1 callers localEff
  have bytes' : Hoare.ByteEffect (rootWrites a) c.state t.state := by
    simpa only [Hoare.ByteEffect,rel.2.2.1,rel.2.2.2.1,rel.2.2.2.2] using bytes
  exact ⟨he.1,he.2.1,he.2.2.1,he.2.2.2.1,bytes'.1,bytes'.2.1,
    he.2.2.2.2.2.2.1,he.2.2.2.2.2.2.2.1,bytes'.2.2⟩

#print axioms stores_run
#print axioms consumed_run
#print axioms header_reads
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Init
