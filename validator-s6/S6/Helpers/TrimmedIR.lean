import S6.Helpers.Loop
import Validator.Showcase.LexerLeaf.Simple.TrimmedEnd

-- @ref LLP 0002.003.001#8-the-s6-pilot — expose each frozen backward branch's exact choice for source composition.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Simple Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 10000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def trimAscii (c : Nat) : Bool := c == 32 || (9 ≤ c && c ≤ 13)
def trimTwo (a : EntryInput) (mem : Mem) (begin cursor c : Nat) : Bool :=
  (begin+2 ≤ cursor) && (byteAt a mem (cursor-2) == 194) && (c == 133 || c == 160)
def trimThreeBytes (a d c : Nat) : Bool :=
  (a == 225 && d == 154 && c == 128) ||
  (a == 226 && d == 128 && ((128 ≤ c && c ≤ 138) || c == 168 || c == 169 || c == 175)) ||
  (a == 226 && d == 129 && c == 159) || (a == 227 && d == 128 && c == 128)
def trimThree (a : EntryInput) (mem : Mem) (begin cursor c : Nat) : Bool :=
  (begin+3 ≤ cursor) && trimThreeBytes (byteAt a mem (cursor-3)) (byteAt a mem (cursor-2)) c

theorem trimmed_ascii_exact (a : EntryInput) (mem : Mem) (begin finish cursor : Nat) (byte : BitVec 8)
    (hn : a.n ≤ 16777214) (hbegin : begin < cursor) (hfinish : cursor ≤ finish) (hlimit : finish ≤ a.n) :
    ∃ env, trimmedExec a mem (("$loadField6",.bits .w8 byte)::trimmedEnv begin finish cursor)
      trimmedSegments.2.1 = .ok (env,if trimAscii byte.toNat then .continueLoop else .normal) ∧
      Symbolic.read env "c@5140" = .ok (.bits .w8 byte) ∧ Symbolic.read env "end@5014" = .ok (u64 (if trimAscii byte.toNat then cursor-1 else cursor)) := by
  have hsub := ofNat64_sub cursor 1 (by omega) (by omega)
  have hsafe := safe_size_sub cursor 1 (by omega) (by omega)
  by_cases h0 : byte.toNat = 32 <;> (try omega) <;>
    by_cases h1 : 9 ≤ byte.toNat <;> (try omega) <;>
    by_cases h2 : byte.toNat ≤ 13 <;> (try omega) <;>
    simp (disch := omega) [h0,h1,h2,trimmedExec,trimmed_atom_load,trimmedEnv,trimmed_ascii_code,trimmedAsciiCode,
      execControl,Symbolic.eval,Symbolic.read,List.find?,
      sourceLengths,Value.asBool,Option.toExcept,Bind.bind,Except.bind,Pure.pure,
      Except.pure,Ty.accepts,show (Width.w64 == Width.w64) = true from rfl,show (Width.w8 == Width.w8) = true from rfl,instBEqWidth.beq,Width.ctorIdx,Width.bits,u64,
      unsigned_eq,unsigned_le,unsigned_ge,unsigned_sub,hsub,hsafe,BitVec.toNat_eq,trimAscii,and_assoc] <;> (first | rfl | constructor <;> rfl)


#print axioms trimmed_ascii_exact

theorem trimmed_two_exact (a : EntryInput) (mem : Mem) (begin finish cursor : Nat) (byte : BitVec 8)
    (hn : a.n ≤ 16777214) (hbegin : begin < cursor) (hfinish : cursor ≤ finish) (hlimit : finish ≤ a.n) :
    ∃ env, trimmedExec a mem (("c@5140",.bits .w8 byte)::trimmedEnv begin finish cursor)
      trimmedSegments.2.2.1 = .ok (env,if trimTwo a mem begin cursor byte.toNat then .continueLoop else .normal) ∧
      Symbolic.read env "c@5140" = .ok (.bits .w8 byte) ∧ Symbolic.read env "end@5014" = .ok (u64 (if trimTwo a mem begin cursor byte.toNat then cursor-2 else cursor)) := by
  have hadd : BitVec.ofNat 64 begin+BitVec.ofNat 64 2 = BitVec.ofNat 64 (begin+2) :=
    (BitVec.ofNat_add begin 2).symm
  have hsafeadd := safe_size_add begin 2 (by omega)
  by_cases hgap : begin+2 ≤ cursor
  · have hsub := ofNat64_sub cursor 2 (by omega) (by omega)
    have hsafe := safe_size_sub cursor 2 (by omega) (by omega)
    have hindex : cursor-2 < a.n+64 := by omega
    by_cases hd : (mem (a.source+BitVec.ofNat 64 (cursor-2))).toNat = 194 <;> (try omega) <;>
      by_cases h0 : byte.toNat = 133 <;> (try omega) <;>
      by_cases h1 : byte.toNat = 160 <;> (try omega) <;>
    all_goals
      refine ⟨_,(by
        change execControl _ _ _ _ _ trimmedTwoCode = _
        repeat' first
        | control_step
        | solve | simp (disch := omega) [hgap,hd,h0,h1,hadd,hsafeadd,hsub,hsafe,hindex,
            trimmedEnv,trimmed_atom_load,Symbolic.eval,Symbolic.read,List.find?,sourceLengths,
            Value.asBool,Value.asNat,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
            Ty.accepts,show (Width.w64 == Width.w64) = true from rfl,
            show (Width.w8 == Width.w8) = true from rfl,Width.bits,u64,byteFetch,
            bits_beq,unsigned_eq,unsigned_lt,unsigned_ge,unsigned_add,unsigned_sub,Nat.mod_eq_of_lt,
            BitVec.toNat_eq,trimAscii,trimTwo,trimThree,trimThreeBytes,byteAt] <;> (first | rfl | constructor <;> rfl)),?cRead,?post⟩
      case cRead => simp [trimmedEnv,Symbolic.read,List.find?,Option.toExcept]
      case post =>
        simp (disch := omega) [*,trimmedEnv,trimAscii,trimTwo,trimThree,trimThreeBytes,byteAt,Symbolic.read,List.find?,Option.toExcept,u64]
  · refine ⟨_,(by
      change execControl _ _ _ _ _ trimmedTwoCode = _
      repeat' first
      | control_step
      | solve | simp (disch := omega) [hgap,hadd,hsafeadd,
          trimmedEnv,trimmed_atom_load,Symbolic.eval,Symbolic.read,List.find?,sourceLengths,
          Value.asBool,Value.asNat,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
          Ty.accepts,show (Width.w64 == Width.w64) = true from rfl,
          show (Width.w8 == Width.w8) = true from rfl,Width.bits,u64,byteFetch,
          bits_beq,unsigned_eq,unsigned_lt,unsigned_ge,unsigned_add,unsigned_sub,Nat.mod_eq_of_lt,
          BitVec.toNat_eq,trimAscii,trimTwo,trimThree,trimThreeBytes,byteAt] <;> (first | rfl | constructor <;> rfl)),?cRead,?post⟩
    case cRead => simp [trimmedEnv,Symbolic.read,List.find?,Option.toExcept]
    case post => simp (disch := omega) [*,trimmedEnv,trimAscii,trimTwo,trimThree,trimThreeBytes,byteAt,Symbolic.read,List.find?,Option.toExcept,u64]


#print axioms trimmed_two_exact

theorem trimmed_three_exact (a : EntryInput) (mem : Mem) (begin finish cursor : Nat) (byte : BitVec 8)
    (hn : a.n ≤ 16777214) (hbegin : begin < cursor) (hfinish : cursor ≤ finish) (hlimit : finish ≤ a.n) :
    ∃ env, trimmedExec a mem (("c@5140",.bits .w8 byte)::trimmedEnv begin finish cursor)
      trimmedSegments.2.2.2 = .ok (env,if trimThree a mem begin cursor byte.toNat then .continueLoop else .normal) ∧
      Symbolic.read env "c@5140" = .ok (.bits .w8 byte) ∧ Symbolic.read env "end@5014" = .ok (u64 (if trimThree a mem begin cursor byte.toNat then cursor-3 else cursor)) := by
  have hadd : BitVec.ofNat 64 begin+BitVec.ofNat 64 3 = BitVec.ofNat 64 (begin+3) :=
    (BitVec.ofNat_add begin 3).symm
  have hsafeadd := safe_size_add begin 3 (by omega)
  by_cases hgap : begin+3 ≤ cursor
  · have hsub := ofNat64_sub cursor 3 (by omega) (by omega)
    have hsafe := safe_size_sub cursor 3 (by omega) (by omega)
    have hsub2 := ofNat64_sub cursor 2 (by omega) (by omega)
    have hsafe2 := safe_size_sub cursor 2 (by omega) (by omega)
    have hindex : cursor-3 < a.n+64 := by omega
    have hindex2 : cursor-2 < a.n+64 := by omega
    by_cases ha : (mem (a.source+BitVec.ofNat 64 (cursor-3))).toNat = 225
    all_goals first
      | guard_hyp ha : (mem (a.source+BitVec.ofNat 64 (cursor-3))).toNat = 225
        by_cases hd : (mem (a.source+BitVec.ofNat 64 (cursor-2))).toNat = 154 <;>
          by_cases hc : byte.toNat = 128 <;> (try omega)
      | by_cases hb : (mem (a.source+BitVec.ofNat 64 (cursor-3))).toNat = 226
        all_goals first
          | guard_hyp hb : (mem (a.source+BitVec.ofNat 64 (cursor-3))).toNat = 226
            by_cases hd : (mem (a.source+BitVec.ofNat 64 (cursor-2))).toNat = 128
            all_goals first
              | guard_hyp hd : (mem (a.source+BitVec.ofNat 64 (cursor-2))).toNat = 128
                by_cases hlo : 128 ≤ byte.toNat <;> (try omega) <;>
                  by_cases hhi : byte.toNat ≤ 138 <;> (try omega) <;>
                  by_cases hc0 : byte.toNat = 168 <;> (try omega) <;>
                  by_cases hc1 : byte.toNat = 169 <;> (try omega) <;>
                  by_cases hc2 : byte.toNat = 175 <;> (try omega)
              | by_cases he : (mem (a.source+BitVec.ofNat 64 (cursor-2))).toNat = 129 <;>
                  by_cases hc : byte.toNat = 159 <;> (try omega)
          | by_cases hz : (mem (a.source+BitVec.ofNat 64 (cursor-3))).toNat = 227
            all_goals first
              | guard_hyp hz : (mem (a.source+BitVec.ofNat 64 (cursor-3))).toNat = 227
                by_cases hd : (mem (a.source+BitVec.ofNat 64 (cursor-2))).toNat = 128 <;>
                  by_cases hc : byte.toNat = 128 <;> (try omega)
              | skip
    all_goals
      refine ⟨_,(by
        change execControl _ _ _ _ _ trimmedThreeCode = _
        repeat' first
        | control_step
        | solve | simp (disch := omega) [*,
            trimmedEnv,trimmed_atom_load,Symbolic.eval,Symbolic.read,List.find?,sourceLengths,
            Value.asBool,Value.asNat,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
            Ty.accepts,show (Width.w64 == Width.w64) = true from rfl,
            show (Width.w8 == Width.w8) = true from rfl,Width.bits,u64,byteFetch,
            bits_beq,unsigned_eq,unsigned_lt,unsigned_le,unsigned_ge,unsigned_add,unsigned_sub,Nat.mod_eq_of_lt,
            BitVec.toNat_eq,trimAscii,trimTwo,trimThree,trimThreeBytes,byteAt] <;> (first | rfl | constructor <;> rfl)),?cRead,?post⟩
      case cRead => simp [trimmedEnv,Symbolic.read,List.find?,Option.toExcept]
      case post =>
        simp (disch := omega) [*,trimmedEnv,trimAscii,trimTwo,trimThree,trimThreeBytes,byteAt,Symbolic.read,List.find?,Option.toExcept,u64]
  · refine ⟨_,(by
      change execControl _ _ _ _ _ trimmedThreeCode = _
      repeat' first
      | control_step
      | solve | simp (disch := omega) [*,
          trimmedEnv,trimmed_atom_load,Symbolic.eval,Symbolic.read,List.find?,sourceLengths,
          Value.asBool,Value.asNat,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
          Ty.accepts,show (Width.w64 == Width.w64) = true from rfl,
          show (Width.w8 == Width.w8) = true from rfl,Width.bits,u64,byteFetch,
          bits_beq,unsigned_eq,unsigned_lt,unsigned_le,unsigned_ge,unsigned_add,unsigned_sub,Nat.mod_eq_of_lt,
          BitVec.toNat_eq,trimAscii,trimTwo,trimThree,trimThreeBytes,byteAt] <;> (first | rfl | constructor <;> rfl)),?cRead,?post⟩
    case cRead => simp [trimmedEnv,Symbolic.read,List.find?,Option.toExcept]
    case post => simp (disch := omega) [*,trimmedEnv,trimAscii,trimTwo,trimThree,trimThreeBytes,byteAt,Symbolic.read,List.find?,Option.toExcept,u64]


#print axioms trimmed_three_exact

def trimDelta (a : EntryInput) (mem : Mem) (begin cursor : Nat) : Nat :=
  let c := byteAt a mem (cursor-1)
  if trimAscii c then 1 else if trimTwo a mem begin cursor c then 2 else if trimThree a mem begin cursor c then 3 else 0

def trimIRFlow (delta : Nat) : Hoare.Symbolic.Flow := if delta = 0 then .breakLoop else .continueLoop

theorem trim_delta_bounds (more : begin < cursor) :
    begin ≤ cursor-trimDelta a mem begin cursor ∧ trimDelta a mem begin cursor ≤ 3 ∧
      (trimDelta a mem begin cursor = 0 ∨ cursor-trimDelta a mem begin cursor < cursor) := by
  by_cases ascii : trimAscii (byteAt a mem (cursor-1)) = true
  · simp only [trimDelta,ascii,ite_true]
    omega
  · by_cases two : trimTwo a mem begin cursor (byteAt a mem (cursor-1)) = true
    · have gap : begin+2 ≤ cursor := by
        have all := two
        simp only [trimTwo,Bool.and_eq_true,decide_eq_true_eq] at all
        exact all.1.1
      simp only [trimDelta,ascii,two,Bool.false_eq_true,ite_false,ite_true]
      omega
    · by_cases three : trimThree a mem begin cursor (byteAt a mem (cursor-1)) = true
      · have gap : begin+3 ≤ cursor := by
          have all := three
          simp only [trimThree,Bool.and_eq_true,decide_eq_true_eq] at all
          exact all.1
        simp only [trimDelta,ascii,two,three,Bool.false_eq_true,ite_false,ite_true]
        omega
      · simp only [trimDelta,ascii,two,three,Bool.false_eq_true,ite_false,Nat.sub_zero]
        exact ⟨Nat.le_of_lt more,by decide,Or.inl trivial⟩

theorem trimmed_iteration_exact (c : Config) (facts : TrimmedFrame a begin finish c cursor)
    (hbegin : begin < cursor) (hfinish : cursor ≤ finish) (hlimit : finish ≤ a.n) :
    ∃ t, Checked lexerS3 a trimmedParts.body c (trimIRFlow (trimDelta a c.state.mem begin cursor)).exit [] t ∧
      t.frame = c.frame ∧ ReadEffect ["begin@4967","finish@4980"] c.frame c.state t.state ∧
      TrimmedFrame a begin finish t (cursor-trimDelta a c.state.mem begin cursor) ∧
      ExitStack (trimIRFlow (trimDelta a c.state.mem begin cursor)) c t := by
  have hn : a.n ≤ 16777214 := facts.1.1.1.1
  let tail2 := Stmt.seq trimmedSegments.2.2.2 .breakLoop
  let tail1 := Stmt.seq trimmedSegments.2.2.1 tail2
  let tail0 := Stmt.seq trimmedSegments.2.1 tail1
  let loadBase := { c with todo := .stmt tail0 :: c.todo }
  let byte := c.state.mem (a.source+BitVec.ofNat 64 (cursor-1))
  obtain ⟨env0,hx0,hbyte0,hend0⟩ := trimmed_load a c.state.mem begin finish cursor hn hbegin hfinish hlimit
  obtain ⟨m0,hp0,hf0,he0,ha0,_⟩ := trimmed_exec_sound loadBase facts.2.1 facts.2.2.1 facts.1
    (agrees_of_inputs facts.2.2.2) hx0
  have facts0 := trimmed_frame_of_read facts hf0 he0 (ha0 "end@5014" (u64 cursor) hend0)
  have hb0 : m0.frame.read m0.state "$loadField6" = .ok (.bits .w8 byte) := ha0 _ _ hbyte0
  let asciiBase := { m0 with todo := .stmt tail1 :: c.todo }
  obtain ⟨env1,hx1,hbyte1,hend1⟩ := trimmed_ascii_exact a m0.state.mem begin finish cursor byte hn hbegin hfinish hlimit
  by_cases ascii : trimAscii byte.toNat = true
  · simp only [ascii,ite_true] at hx1 hend1
    obtain ⟨m1,hp1,hf1,he1,ha1,hs1⟩ := trimmed_exec_sound asciiBase facts0.2.1 facts0.2.2.1 facts0.1
      (agrees_of_inputs (inputs_cons hb0 facts0.2.2.2)) hx1
    have hf01 : m1.frame = c.frame := hf1.trans hf0
    have he01 : ReadEffect ["begin@4967","finish@4980"] c.frame c.state m1.state :=
      he0.trans (by simpa only [asciiBase,loadBase,hf0] using he1)
    have delta : trimDelta a c.state.mem begin cursor = 1 := by simp [trimDelta,byteAt,byte,ascii]
    refine ⟨m1,?_,hf01,he01,?_,?_⟩
    · rw [delta,trimIRFlow,ite_eq_right (by decide),trimmed_segments]
      exact checked_seq hp0 (checked_seq_exit hp1 (by intro h; cases h))
    · rw [delta]
      exact trimmed_frame_of_read facts hf01 he01 (ha1 _ _ hend1)
    · simpa only [delta,trimIRFlow,ite_eq_right (by decide : (1:Nat) ≠ 0),ExitStack,asciiBase,loopExit] using hs1
  · simp only [ascii,ite_false] at hx1 hend1
    obtain ⟨m1,hp1,hf1,he1,ha1,_⟩ := trimmed_exec_sound asciiBase facts0.2.1 facts0.2.2.1 facts0.1
      (agrees_of_inputs (inputs_cons hb0 facts0.2.2.2)) hx1
    have hf01 : m1.frame = c.frame := hf1.trans hf0
    have he01 : ReadEffect ["begin@4967","finish@4980"] c.frame c.state m1.state :=
      he0.trans (by simpa only [asciiBase,loadBase,hf0] using he1)
    have facts1 := trimmed_frame_of_read facts hf01 he01 (ha1 "end@5014" (u64 cursor) hend1)
    have hb1 : m1.frame.read m1.state "c@5140" = .ok (.bits .w8 byte) := ha1 _ _ hbyte1
    let twoBase := { m1 with todo := .stmt tail2 :: c.todo }
    obtain ⟨env2,hx2,hbyte2,hend2⟩ := trimmed_two_exact a m1.state.mem begin finish cursor byte hn hbegin hfinish hlimit
    have hm1 : m1.state.mem = c.state.mem := he01.1.2.1
    rw [hm1] at hx2 hend2
    by_cases two : trimTwo a c.state.mem begin cursor byte.toNat = true
    · simp only [two,ite_true] at hx2 hend2
      rw [← hm1] at hx2
      obtain ⟨m2,hp2,hf2,he2,ha2,hs2⟩ := trimmed_exec_sound twoBase facts1.2.1 facts1.2.2.1 facts1.1
        (agrees_of_inputs (inputs_cons hb1 facts1.2.2.2)) hx2
      have hf012 : m2.frame = c.frame := hf2.trans hf01
      have he012 : ReadEffect ["begin@4967","finish@4980"] c.frame c.state m2.state :=
        he01.trans (by simpa only [twoBase,hf01] using he2)
      have delta : trimDelta a c.state.mem begin cursor = 2 := by simp [trimDelta,byteAt,byte,ascii,two]
      refine ⟨m2,?_,hf012,he012,?_,?_⟩
      · rw [delta,trimIRFlow,ite_eq_right (by decide),trimmed_segments]
        exact checked_seq hp0 (checked_seq hp1 (checked_seq_exit hp2 (by intro h; cases h)))
      · rw [delta]
        exact trimmed_frame_of_read facts hf012 he012 (ha2 _ _ hend2)
      · simpa only [delta,trimIRFlow,ite_eq_right (by decide : (2:Nat) ≠ 0),ExitStack,twoBase,loopExit] using hs2
    · simp only [two,ite_false] at hx2 hend2
      rw [← hm1] at hx2
      obtain ⟨m2,hp2,hf2,he2,ha2,_⟩ := trimmed_exec_sound twoBase facts1.2.1 facts1.2.2.1 facts1.1
        (agrees_of_inputs (inputs_cons hb1 facts1.2.2.2)) hx2
      have hf012 : m2.frame = c.frame := hf2.trans hf01
      have he012 : ReadEffect ["begin@4967","finish@4980"] c.frame c.state m2.state :=
        he01.trans (by simpa only [twoBase,hf01] using he2)
      have facts2 := trimmed_frame_of_read facts hf012 he012 (ha2 "end@5014" (u64 cursor) hend2)
      have hb2 : m2.frame.read m2.state "c@5140" = .ok (.bits .w8 byte) := ha2 _ _ hbyte2
      let threeBase := {m2 with todo := .stmt .breakLoop :: c.todo}
      obtain ⟨env3,hx3,hbyte3,hend3⟩ := trimmed_three_exact a m2.state.mem begin finish cursor byte hn hbegin hfinish hlimit
      have hm2 : m2.state.mem = c.state.mem := he012.1.2.1
      rw [hm2] at hx3 hend3
      by_cases three : trimThree a c.state.mem begin cursor byte.toNat = true
      · simp only [three,ite_true] at hx3 hend3
        rw [← hm2] at hx3
        obtain ⟨m3,hp3,hf3,he3,ha3,hs3⟩ := trimmed_exec_sound threeBase facts2.2.1 facts2.2.2.1 facts2.1
          (agrees_of_inputs (inputs_cons hb2 facts2.2.2.2)) hx3
        have hf0123 : m3.frame = c.frame := hf3.trans hf012
        have he0123 : ReadEffect ["begin@4967","finish@4980"] c.frame c.state m3.state :=
          he012.trans (by simpa only [threeBase,hf012] using he3)
        have delta : trimDelta a c.state.mem begin cursor = 3 := by simp [trimDelta,byteAt,byte,ascii,two,three]
        refine ⟨m3,?_,hf0123,he0123,?_,?_⟩
        · rw [delta,trimIRFlow,ite_eq_right (by decide),trimmed_segments]
          exact checked_seq hp0 (checked_seq hp1 (checked_seq hp2 (checked_seq_exit hp3 (by intro h; cases h))))
        · rw [delta]
          exact trimmed_frame_of_read facts hf0123 he0123 (ha3 _ _ hend3)
        · simpa only [delta,trimIRFlow,ite_eq_right (by decide : (3:Nat) ≠ 0),ExitStack,threeBase,loopExit] using hs3
      · simp only [three,Bool.false_eq_true,ite_false] at hx3 hend3
        rw [← hm2] at hx3
        obtain ⟨m3,hp3,hf3,he3,ha3,_⟩ := trimmed_exec_sound threeBase facts2.2.1 facts2.2.2.1 facts2.1
          (agrees_of_inputs (inputs_cons hb2 facts2.2.2.2)) hx3
        have hf0123 : m3.frame = c.frame := hf3.trans hf012
        have he0123 : ReadEffect ["begin@4967","finish@4980"] c.frame c.state m3.state :=
          he012.trans (by simpa only [threeBase,hf012] using he3)
        let final := {m3 with todo := .stmt .breakLoop :: c.todo}
        have delta : trimDelta a c.state.mem begin cursor = 0 := by simp [trimDelta,byteAt,byte,ascii,two,three]
        have hp4 : Checked lexerS3 a .breakLoop {m3 with todo := c.todo} .breakLoop [] final :=
          ⟨0,.breakLoop (.refl _) rfl rfl,trivial,immutable_refl lexerS3 a _⟩
        refine ⟨final,?_,hf0123,he0123,?_,?_⟩
        · rw [delta,trimIRFlow,ite_eq_left rfl,trimmed_segments]
          exact checked_seq hp0 (checked_seq hp1 (checked_seq hp2 (checked_seq hp3 hp4)))
        · rw [delta,Nat.sub_zero]
          exact trimmed_frame_of_read facts hf0123 he0123 (ha3 _ _ hend3)
        · rw [delta,trimIRFlow,ite_eq_left rfl]
          intro mode; rfl

#print axioms trim_delta_bounds
#print axioms trimmed_iteration_exact
end S6.Pilot
