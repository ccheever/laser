import S4Shape.V2.Prep.ScanFrameBounds
import Validator.Showcase.LexerLeaf.Simple.Frame

-- @ref LLP 0002.003#118-s4-the-route — retain the exact existing S3 four-store access log for a scratch-frame call, so its enclosing template footprint can be recovered by prefix cancellation.
namespace S4Shape.Callee.ScanTemplateSites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.Symbolic Simple Scanners
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

 theorem model_run (tokens : Tokens a c) (ready : FrameReady LaserFragment.fn_946 c)
    (inputs : Inputs c [("at@1288",u64 index),("depth@1298",.bits .w32 depth)])
    (bound : index < a.tokenCapacity) :
    ∃ t n, Steps lexerS3 n {c with todo := .stmt LaserFragment.fn_946.body :: c.todo} t ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧ t.state.accesses = (frameModel a c.state index depth).accesses := by
  obtain ⟨env,run⟩ := frame_exec a c.state index depth tokens.1.1.2.2.1 bound
  rw [←frame_code] at run
  obtain ⟨t,path,frame,rel,agree⟩ := execStores_sound lexerS3 a c (tokenLookup a)
    (token_lookup_sound tokens) c ready.2.2.1 ready.2.2.2.1 (Simple.agrees_of_inputs inputs)
    (storeRelation_refl c _) (token_lengths tokens) run
  exact ⟨t,path.count,path.segment.path,frame,segment_callers path.segment,rel.2.2.2.2⟩

 def firstEvent (a : EntryInput) (index : Nat) : Access :=
   ⟨"toks",.tokens,true,tokenAddress a index 0,4,⟨"scan.lsr",51,3,[]⟩⟩

 theorem model_first_event (a : EntryInput) (s : State) (index : Nat) (depth : BitVec 32) :
    ∃ later, (frameModel a s index depth).accesses = later ++ firstEvent a index :: s.accesses := by
  exact ⟨[⟨"toks",.tokens,true,tokenAddress a index 12,4,⟨"scan.lsr",54,3,[]⟩⟩,
    ⟨"toks",.tokens,true,tokenAddress a index 8,4,⟨"scan.lsr",53,3,[]⟩⟩,
    ⟨"toks",.tokens,true,tokenAddress a index 4,4,⟨"scan.lsr",52,3,[]⟩⟩],rfl⟩

 theorem template_covers_slot (pre : TemplatePre a entry) (tokens : Tokens a c)
    (indexBound : index < a.tokenCapacity) (written : templateWrites a entry (tokenAddress a index 0)) :
    ∀ addr, TokenRange a index 1 addr → templateWrites a entry addr := by
  obtain ⟨start,limit,scratch,eq,bound⟩ := footprint_eq pre
  rw [eq] at written ⊢
  have address := token_address_nat (token_nowrap tokens) indexBound (by decide : 0 ≤ 15)
  simp only [TokenRange,ByteRange,address] at written ⊢
  intro addr inside
  constructor <;> omega

#print axioms model_run
#print axioms template_covers_slot
end S4Shape.Callee.ScanTemplateSites
