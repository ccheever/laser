import Validator.Showcase.LexerLeaf.Simple.TrimmedLoad
import Validator.Showcase.LexerLeaf.Simple.TrimmedAscii
import Validator.Showcase.LexerLeaf.Simple.TrimmedTwo
import Validator.Showcase.LexerLeaf.Simple.TrimmedThree
import Validator.Showcase.LexerLeaf.Simple.TrimmedHelpers

/-!
[inferred] Compose the four frozen pieces without retaining dead temporaries.
Every continuing iteration strictly decreases its cursor and preserves the
nearest enclosing loop marker; every break preserves the current cursor.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — four exits and checked iteration paths.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

 theorem trimmed_iteration (c : Config) (facts : TrimmedFrame a begin finish c cursor)
    (hbegin : begin < cursor) (hfinish : cursor ≤ finish) (hlimit : finish ≤ a.n) :
    ∃ flow t next, Checked lexerS3 a trimmedParts.body c flow.exit flow.values t ∧
      t.frame = c.frame ∧ ReadEffect ["begin@4967","finish@4980"] c.frame c.state t.state ∧
      TrimmedFrame a begin finish t next ∧ begin ≤ next ∧ next ≤ cursor ∧
      ((flow = .breakLoop ∧ next = cursor) ∨ (flow = .continueLoop ∧ next < cursor)) ∧
      ExitStack flow c t := by
  have hn : a.n ≤ 16777214 := facts.1.1.1.1
  let tail2 := Stmt.seq trimmedSegments.2.2.2 .breakLoop
  let tail1 := Stmt.seq trimmedSegments.2.2.1 tail2
  let tail0 := Stmt.seq trimmedSegments.2.1 tail1
  let loadBase := { c with todo := .stmt tail0 :: c.todo }
  let byte := c.state.mem (a.source+BitVec.ofNat 64 (cursor-1))
  obtain ⟨env0,hx0,hbyte0,hend0⟩ := trimmed_load a c.state.mem begin finish cursor hn hbegin hfinish hlimit
  obtain ⟨m0,hp0,hf0,he0,ha0,_⟩ := trimmed_exec_sound loadBase facts.2.1 facts.2.2.1 facts.1
    (agrees_of_inputs facts.2.2.2) hx0
  have hread0 := ha0 "end@5014" (u64 cursor) hend0
  have facts0 := trimmed_frame_of_read facts hf0 he0 hread0
  have hb0 : m0.frame.read m0.state "$loadField6" = .ok (.bits .w8 byte) := ha0 _ _ hbyte0
  let asciiBase := { m0 with todo := .stmt tail1 :: c.todo }
  obtain ⟨env1,flow1,hx1,hbyte1,hchoice1⟩ := trimmed_ascii a m0.state.mem begin finish cursor byte hn hbegin hfinish hlimit
  obtain ⟨m1,hp1,hf1,he1,ha1,hs1⟩ := trimmed_exec_sound asciiBase facts0.2.1 facts0.2.2.1 facts0.1
    (agrees_of_inputs (inputs_cons hb0 facts0.2.2.2)) hx1
  have hf01 : m1.frame = c.frame := hf1.trans hf0
  have he01 : ReadEffect ["begin@4967","finish@4980"] c.frame c.state m1.state :=
    he0.trans (by simpa only [asciiBase,loadBase,hf0] using he1)
  rcases hchoice1 with ⟨rfl,hend1⟩ | ⟨next,rfl,hlo,hlt,hend1⟩
  · have hread1 := ha1 "end@5014" (u64 cursor) hend1
    have facts1 := trimmed_frame_of_read facts hf01 he01 hread1
    have hb1 : m1.frame.read m1.state "c@5140" = .ok (.bits .w8 byte) := ha1 _ _ hbyte1
    let twoBase := { m1 with todo := .stmt tail2 :: c.todo }
    obtain ⟨env2,flow2,hx2,hbyte2,hchoice2⟩ := trimmed_two a m1.state.mem begin finish cursor byte hn hbegin hfinish hlimit
    obtain ⟨m2,hp2,hf2,he2,ha2,hs2⟩ := trimmed_exec_sound twoBase facts1.2.1 facts1.2.2.1 facts1.1
      (agrees_of_inputs (inputs_cons hb1 facts1.2.2.2)) hx2
    have hf012 : m2.frame = c.frame := hf2.trans hf01
    have he012 : ReadEffect ["begin@4967","finish@4980"] c.frame c.state m2.state :=
      he01.trans (by simpa only [twoBase,hf01] using he2)
    rcases hchoice2 with ⟨rfl,hend2⟩ | ⟨next,rfl,hlo,hlt,hend2⟩
    · have hread2 := ha2 "end@5014" (u64 cursor) hend2
      have facts2 := trimmed_frame_of_read facts hf012 he012 hread2
      have hb2 : m2.frame.read m2.state "c@5140" = .ok (.bits .w8 byte) := ha2 _ _ hbyte2
      let threeBase := { m2 with todo := .stmt .breakLoop :: c.todo }
      obtain ⟨env3,flow3,hx3,hbyte3,hchoice3⟩ := trimmed_three a m2.state.mem begin finish cursor byte hn hbegin hfinish hlimit
      obtain ⟨m3,hp3,hf3,he3,ha3,hs3⟩ := trimmed_exec_sound threeBase facts2.2.1 facts2.2.2.1 facts2.1
        (agrees_of_inputs (inputs_cons hb2 facts2.2.2.2)) hx3
      have hf0123 : m3.frame = c.frame := hf3.trans hf012
      have he0123 : ReadEffect ["begin@4967","finish@4980"] c.frame c.state m3.state :=
        he012.trans (by simpa only [threeBase,hf012] using he3)
      rcases hchoice3 with ⟨rfl,hend3⟩ | ⟨next,rfl,hlo,hlt,hend3⟩
      · let final := { m3 with todo := .stmt .breakLoop :: c.todo }
        have hp4 : Checked lexerS3 a .breakLoop { m3 with todo := c.todo } .breakLoop [] final :=
          ⟨0,.breakLoop (.refl _) rfl rfl,trivial,immutable_refl lexerS3 a _⟩
        refine ⟨.breakLoop,final,cursor,?_,hf0123,he0123,?_,by omega,by omega,Or.inl ⟨rfl,rfl⟩,?_⟩
        · rw [trimmed_segments]
          exact checked_seq hp0 (checked_seq hp1 (checked_seq hp2 (checked_seq hp3 hp4)))
        · exact trimmed_frame_of_read facts hf0123 he0123 (ha3 _ _ hend3)
        · intro mode; rfl
      · refine ⟨.continueLoop,m3,next,?_,hf0123,he0123,?_,hlo,by omega,Or.inr ⟨rfl,hlt⟩,hs3⟩
        · rw [trimmed_segments]
          exact checked_seq hp0 (checked_seq hp1 (checked_seq hp2 (checked_seq_exit hp3 (by intro h; cases h))))
        · exact trimmed_frame_of_read facts hf0123 he0123 (ha3 _ _ hend3)
    · refine ⟨.continueLoop,m2,next,?_,hf012,he012,?_,hlo,by omega,Or.inr ⟨rfl,hlt⟩,hs2⟩
      · rw [trimmed_segments]
        exact checked_seq hp0 (checked_seq hp1 (checked_seq_exit hp2 (by intro h; cases h)))
      · exact trimmed_frame_of_read facts hf012 he012 (ha2 _ _ hend2)
  · refine ⟨.continueLoop,m1,next,?_,hf01,he01,?_,hlo,by omega,Or.inr ⟨rfl,hlt⟩,hs1⟩
    · rw [trimmed_segments]
      exact checked_seq hp0 (checked_seq_exit hp1 (by intro h; cases h))
    · exact trimmed_frame_of_read facts hf01 he01 (ha1 _ _ hend1)

#print axioms trimmed_iteration
end Validator.Showcase.FragmentV1.Lexer.Simple
