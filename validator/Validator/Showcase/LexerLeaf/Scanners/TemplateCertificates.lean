import Validator.Showcase.LexerLeaf.Scanners.TemplateActionEval
import Validator.Showcase.LexerLeaf.Scanners.TemplateModel

/-!
[inferred] Shared scalar postconditions for the finite template execution paths.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — bounded cursor and frame facts accompany certificates.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

variable {start limit scratch frames cursor : Nat} {env : Env} {c : Config}

def TemplateKnown (env : Env) (start limit scratch frames cursor : Nat) : Prop :=
  ∀ pair ∈ quoteEnv start limit scratch frames cursor, Symbolic.read env pair.1 = .ok pair.2

theorem template_known_inputs (agree : Agrees c.frame c.state env) (h : TemplateKnown env start limit scratch frames cursor) :
    Inputs c (quoteEnv start limit scratch frames cursor) := fun pair hp => agree _ _ (h pair hp)

macro "template_known" : tactic => `(tactic| (
  intro pair hp
  simp only [quoteEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
  rcases hp with rfl|rfl|rfl|rfl|rfl <;>
    simp [*,Symbolic.read,List.find?,Option.toExcept,u64]))

macro "template_cert_for" code:ident : tactic => `(tactic| (
  change execTrackedControl _ _ _ _ _ $code = _
  repeat' first
  | simp only [Prod.fst,Prod.snd]
  | template_quote_step
  | tracked_control_step
  | simp (disch := omega) [*,templateActionExec,templateRead64,templateRead32,templatePut,
      quoteEnv,templateProtected,templateLengths,sourceLengths,Symbolic.evalList,Symbolic.eval,Symbolic.read,List.find?,
      Value.asBool,Value.asNat,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
      show (Width.w64 == Width.w64) = true from rfl,show (Width.w32 == Width.w32) = true from rfl,
      show (Width.w8 == Width.w8) = true from rfl,Width.bits,u64,u8,byteAt,bits_beq,
      unsigned_eq,unsigned_lt,unsigned_ge,unsigned_le,unsigned_add,unsigned_sub,Nat.mod_eq_of_lt]
      <;> try (first | omega | rfl | constructor <;> (first | omega | rfl))))

macro "template_cert" : tactic => `(tactic| template_cert_for templateBodyCode)

end Validator.Showcase.FragmentV1.Lexer.Scanners
