import Validator.Showcase.LexerLeaf.Scanners.TemplateCertificates

/-!
[inferred] Initialization uses the frame summary; cursor setup has separate small certificates.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — checked template entry prefix.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def templateParamEnv (start limit scratch : Nat) : Env :=
  [("start@1450",u64 start),("limit@1463",u64 limit),("scratch@1476",u64 scratch)]
def templateInitEnv (start limit scratch : Nat) : Env :=
  ("$lhs3",u64 start)::("frames@1544",u64 1)::templateParamEnv start limit scratch
def templatePreparedEnv (start limit scratch : Nat) : Env :=
  ("$initializer5",u64 (start+1))::templateInitEnv start limit scratch

def TemplateKnows (env inputs : Env) : Prop :=
  ∀ pair ∈ inputs, Symbolic.read env pair.1 = .ok pair.2

macro "template_prefix_known" : tactic => `(tactic| (
  intro pair hp
  simp only [templateInitEnv,templateParamEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
  rcases hp with rfl|rfl|rfl|rfl|rfl <;> simp [*,Symbolic.read,List.find?,Option.toExcept,u64]))

theorem template_init_exec (a : EntryInput) (snapshot : Mem) (start limit scratch slots : Nat)
    (hs : start < limit) (room : limit-start ≤ slots) (tail : TemplateTail a committed scratch slots) :
    ∃ env, templateExec a snapshot start limit scratch slots (templateParamEnv start limit scratch,noDepths) templateInitCode =
      .ok ((env,setDepth noDepths 0 0),.normal) ∧ TemplateKnows env (templateInitEnv start limit scratch) := by
  have hscratch : scratch < 2^64 := by have hc := tail.2.1; have hb := tail.2.2; omega
  have hlo : scratch ≤ scratch := Nat.le_refl _
  have hhi : scratch < scratch+slots := by omega
  refine ⟨_,(by
    unfold templateParamEnv
    template_cert_for templateInitCode),?_⟩
  template_prefix_known

theorem template_cursor_prep_exec (a : EntryInput) (snapshot : Mem) (start limit scratch slots : Nat) (model : Depths)
    (hn : a.n ≤ 16777214) (hs : start < limit) (hl : limit ≤ a.n) :
    ∃ env, templateExec a snapshot start limit scratch slots (templateInitEnv start limit scratch,model) templateCursorPrepCode =
      .ok ((env,model),.normal) ∧ TemplateKnows env (templatePreparedEnv start limit scratch) := by
  have hsafe := safe_size_add start 1 (by omega)
  have hadd : BitVec.ofNat 64 start+BitVec.ofNat 64 1 = BitVec.ofNat 64 (start+1) := (BitVec.ofNat_add start 1).symm
  refine ⟨_,(by
    unfold templateInitEnv templateParamEnv
    template_cert_for templateCursorPrepCode),?_⟩
  intro pair hp
  simp only [templatePreparedEnv,templateInitEnv,templateParamEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
  rcases hp with rfl|rfl|rfl|rfl|rfl|rfl <;> simp [*,Symbolic.read,List.find?,Option.toExcept,u64]

theorem template_cursor_assign_exec (a : EntryInput) (snapshot : Mem) (start limit scratch slots : Nat) (model : Depths) :
    ∃ env, templateExec a snapshot start limit scratch slots (templatePreparedEnv start limit scratch,model) templateCursorAssignCode =
      .ok ((env,model),.normal) ∧ TemplateKnown env start limit scratch 1 (start+1) := by
  refine ⟨_,(by
    unfold templatePreparedEnv templateInitEnv templateParamEnv
    template_cert_for templateCursorAssignCode),?_⟩
  template_known

#print axioms template_init_exec
end Validator.Showcase.FragmentV1.Lexer.Scanners
