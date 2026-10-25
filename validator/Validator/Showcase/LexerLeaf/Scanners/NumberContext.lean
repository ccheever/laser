import Validator.Showcase.LexerLeaf.Scanners.NumberFacts
import Validator.Showcase.LexerLeaf.Scanners.NumberSequence

/-!
[inferred] Phase composition carries a cumulative read-only effect from the original caller.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — numeric fresh-cell and byte footprints.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
variable {a : EntryInput} {before c t : Config} {readonly names : List Name}

 theorem number_effect_protect (h : AllocReadEffect names f st next)
    (subset : ∀ name ∈ readonly, name ∈ names) : AllocReadEffect readonly f st next :=
  ⟨h.grows,h.memory,h.initialized,h.outside,(fun name hn => h.params name (subset name hn)),h.fresh,h.reads⟩

structure NumberContext (a : EntryInput) (before : Config) (readonly : List Name)
    (f : Frame) (st : State) (callers : List Caller) : Prop where
  facts : NumericFrame a f st callers
  frame : f = before.frame
  scope : callers = before.callers
  effect : AllocReadEffect readonly before.frame before.state st

 theorem NumberContext.next (h : NumberContext a before readonly c.frame c.state c.callers)
    (frame : t.frame = c.frame) (scope : t.callers = c.callers)
    (effect : AllocReadEffect readonly c.frame c.state t.state) :
    NumberContext a before readonly t.frame t.state t.callers :=
  ⟨h.facts.of_alloc frame scope effect,frame.trans h.frame,scope.trans h.scope,
    h.effect.trans (by simpa only [h.frame] using effect)⟩

 theorem NumberContext.protect (h : NumberContext a before names f st callers)
    (subset : ∀ name ∈ readonly, name ∈ names) : NumberContext a before readonly f st callers :=
  ⟨h.facts,h.frame,h.scope,number_effect_protect h.effect subset⟩

 theorem number_atom_exec (stmt : Stmt) (atom : numberHasLoop stmt = false ∨ ∀ l r, stmt ≠ .seq l r)
    (context : NumberContext a before readonly c.frame c.state c.callers)
    (input : Agrees c.frame c.state env) (executed : numberExec readonly a c.state.mem env stmt = .ok (env',flow))
    (post : NumericPost)
    (continue_ : ∀ (t : Config), NumberContext a before readonly t.frame t.state t.callers →
      Agrees t.frame t.state env' → post flow t.frame t.state t.callers) :
    numberWP a stmt post c.frame c.state c.callers := by
  apply number_wp_atom stmt post atom
  intro todo
  let d : Config := ⟨c.state,c.frame,todo,c.callers⟩
  obtain ⟨t,path,frame,effect,agree,_⟩ := number_exec_sound d context.facts.source context.facts.pool context.facts.live
    context.facts.shape context.facts.distinct input executed
  exact ⟨flow,t,path,continue_ t (context.next frame (checked_callers (c := d) path) effect) agree⟩

#print axioms number_atom_exec
end Validator.Showcase.FragmentV1.Lexer.Scanners
