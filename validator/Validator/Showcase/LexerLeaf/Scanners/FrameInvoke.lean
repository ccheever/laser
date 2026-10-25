import Validator.Showcase.LexerLeaf.Scanners.FramePrepare

/-!
[inferred] Initialized template records are obtained solely from C1's frame summary.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — no callee-body reproof.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {c : Config} {index committed scratch slots : Nat} {depth : BitVec 32}

theorem call_frame (tokens : Tokens a c) (live : Live c)
    (tail : TemplateTail a committed scratch slots) (hlo : scratch ≤ index) (hhi : index < scratch+slots)
    (prefixTokens : TokenPrefix a c committed)
    (arg1 arg2 : Name) (ba1 ba2 : Binding) (site : Site)
    (harg1 : c.frame.binding arg1 = .ok ba1) (hread1 : c.frame.read c.state arg1 = .ok (u64 index))
    (harg2 : c.frame.binding arg2 = .ok ba2) (hread2 : c.frame.read c.state arg2 = .ok (.bits .w32 depth)) :
    ∃ t, Checked lexerS3 a (.call [] "frame" [.buffer "toks",.value (.local arg1),.value (.local arg2)] site) c .normal [] t ∧
      t.frame = c.frame ∧ AllocEffect lexerS3 a readonly (TokenRange a index 1) c.frame c.state t.state ∧
      Initialized t a.tokens (16*index) 16 ∧ readToken t.state.mem a.tokens index = ⟨depth,0,0,0⟩ ∧
      TokenPrefix a t committed := by
  let callee := frameCallee a c index depth
  let pre : Assertion := fun d => d.frame.function = "frame" ∧ Entry LaserFragment.fn_946 callee d ∧ Tokens a d ∧
    TemplateTail a committed scratch slots ∧ scratch ≤ index ∧ index < scratch+slots ∧ TokenPrefix a d committed ∧
    Inputs d [("at@1288",u64 index),("depth@1298",.bits .w32 depth)]
  let Q : Assertion := fun d => Initialized d a.tokens (16*index) 16 ∧
    readToken d.state.mem a.tokens index = ⟨depth,0,0,0⟩ ∧ TokenPrefix a d committed
  have admitted : pre callee :=
    ⟨rfl,⟨rfl,frame_ready live⟩,frame_tokens tokens,tail,hlo,hhi,prefixTokens,frame_inputs a c index depth⟩
  have entryCells : ∀ cell, cell < c.state.nextCell → callee.state.cells cell = c.state.cells cell := by
    intro cell hc
    simp [callee,frameCallee,State.setCell,show cell ≠ c.state.nextCell from by omega,
      show cell ≠ c.state.nextCell+1 from by omega]
  have frameBounds : ∀ b ∈ callee.frame.bindings, c.state.nextCell ≤ b.cell := by
    intro b hb
    have hm : b.cell ∈ callee.frame.bindings.map (·.cell) := List.mem_map.mpr ⟨b,hb,rfl⟩
    change b.cell ∈ (frameFrame c.state.nextCell _).bindings.map (·.cell) at hm
    rw [frame_frame_cells] at hm
    obtain ⟨j,hj,he⟩ := List.mem_map.mp hm
    omega
  obtain ⟨last,t,path,effect,hQ,hframe,heffect,hstate⟩ := void_call (readonly := readonly) c callee LaserFragment.fn_946 "frame"
    [.buffer "toks",.value (.local arg1),.value (.local arg2)] site pre Q
    (frame_prepare tokens live arg1 arg2 ba1 ba2 harg1 hread1 harg2 hread2) rfl admitted
    (Simple.frame a callee committed scratch slots index depth LaserFragment.fn_946 (by rfl))
    rfl rfl rfl (by change c.state.nextCell ≤ c.state.nextCell+10; omega) entryCells frameBounds rfl rfl live.bounds
  exact ⟨t,path,hframe,heffect,by simpa only [Initialized,hstate] using hQ.1,
    by simpa only [hstate] using hQ.2.1,by simpa only [TokenPrefix,Initialized,hstate] using hQ.2.2⟩

#print axioms call_frame
end Validator.Showcase.FragmentV1.Lexer.Scanners
