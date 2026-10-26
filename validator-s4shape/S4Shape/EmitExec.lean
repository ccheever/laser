import S4Shape.EmitCode
import Validator.Showcase.LexerLeaf.Simple.EmitExec

-- @ref LLP 0002.003#118-s4-the-route — execute the exact flat stores under frozen emit bounds.
namespace S4Shape.EmitProof
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open Showcase.FragmentV1.Lexer.Simple
set_option maxRecDepth 1000000
set_option maxHeartbeats 8000000
set_option linter.unusedSimpArgs false
set_option backward.isDefEq.respectTransparency false

def flatModel (a : EntryInput) (before : State) (s : LexState) (kind begin finish col : Nat) : State :=
  if s.nref = 0 then
    storeToken a before s.ntok (emittedToken s kind begin finish col)
      ⟨"lexer.lsr",51,5,[]⟩ ⟨"lexer.lsr",51,5,[]⟩ ⟨"lexer.lsr",51,5,[]⟩ ⟨"lexer.lsr",51,5,[]⟩
  else before

theorem flat_exec (a : EntryInput) (before : State) (s : LexState) (kind begin finish col available : Nat)
    (hn : a.n ≤ 16777214) (hcap : a.tokenCapacity < 2^53)
    (bounded : s.Bounded a) (credit : Credit a s.ntok available)
    (hk : kind ≤ 41) (hb : begin ≤ finish) (hf : finish ≤ a.n)
    (hc : 1 ≤ col) (hcol : col+(finish-begin) ≤ a.n+1)
    (availableIf : s.nref = 0 → 1 ≤ available) :
    ∃ env, execTracked (storeAtom (tokenLookup a) (tokenLengths a)) flatLocals
      emitProtected (tokenLengths a) (emitEnv kind begin finish col s,before) flatCode =
      .ok ((env,flatModel a before s kind begin finish col),some []) ∧
      EnvInputs env (({s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)}).values "s@989") := by
  have hnref : s.nref < 2^64 := by have hb := bounded.2.1; omega
  have hntok : s.ntok < 2^64 := by have hb := bounded.1; omega
  have hcapacity : a.tokenCapacity < 2^64 := by omega
  have hbegin : begin < 2^64 := by omega
  have hfinish : finish < 2^64 := by omega
  have hcolumn : col < 2^64 := by omega
  have hbegin32 : begin ≤ 4294967295 := by omega
  have hfinish32 : finish ≤ 4294967295 := by omega
  have hcolumn32 : col ≤ 16777215 := by omega
  have hcolB : col < 2^32 := by omega
  have hsafeShift := safe_shl8 (BitVec.ofNat 32 col) (by simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt hcolB]; omega)
  have hshift := shift8_ofNat32 col
  have hpacked := packed32_toNat col kind hcolumn32 (by omega)
  have hbeginRange : (0 : Int) ≤ begin ∧ (begin : Int) ≤ 4294967295 := by omega
  have hfinishRange : (0 : Int) ≤ finish ∧ (finish : Int) ≤ 4294967295 := by omega
  have hcolRange : (0 : Int) ≤ col ∧ (col : Int) ≤ 4294967295 := by omega
  have hpackRange : (0 : Int) ≤ 256*(col : Int)+(kind : Int) ∧ 256*(col : Int)+(kind : Int) ≤ 4294967295 := by omega
  have hcol24Range : (0 : Int) ≤ col ∧ (col : Int) ≤ 16777215 := by omega
  by_cases hzero : s.nref = 0
  · have hi : s.ntok < a.tokenCapacity := by have ha := availableIf hzero; rcases credit with ⟨h0,h1⟩; omega
    have hsafe := safe_size_add s.ntok 1 (by have ha := bounded.1; omega)
    have hadd : BitVec.ofNat 64 s.ntok+BitVec.ofNat 64 1 = BitVec.ofNat 64 (s.ntok+1) := (BitVec.ofNat_add _ _).symm
    refine ⟨_,(by
      simp only [flatCode,block,List.foldr,Rewrite.eq,Rewrite.bin,Rewrite.bits,flatModel,hzero,ite_true,ite_false]
      repeat' first
      | tracked_step
      | solve | simp (disch := omega) [*,flatLocals,storeAtom,emitEnv,LexState.values,emitProtected,
        Symbolic.eval,Symbolic.evalList,Symbolic.read,List.find?,tokenLookup,tokenLayout,tokenLengths,
        flatModel,emittedToken,storeToken,tokenBuffer,tokenField,tokenAddress,hzero,hi,
        hnref,hntok,hcapacity,hbegin,hfinish,hcolumn,Nat.mod_eq_of_lt,Ty.accepts,
        show (Width.w32 == Width.w32) = true from rfl,show (Width.w64 == Width.w64) = true from rfl,
        Width.bits,u64,u32,bits_beq,unsigned_eq,unsigned_lt,unsigned_add,unsigned_int,
        unsigned_shl8,unsigned_or32,hsafeShift,hshift,hsafe,hadd,hpacked,
        Value.asBool,Value.asNat,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
        Value.asInt,integer,show Value.asInt .signed (.bits .w64 8) = .ok 8 from rfl,
        show (Signedness.unsigned == Signedness.signed) = false from rfl,
        show (Signedness.signed == Signedness.signed) = true from rfl,
        show (8#64).toInt = 8 from rfl] <;> (first | rfl | constructor <;> rfl)),?_⟩
    intro pair hp
    simp only [LexState.values,List.mem_cons,List.mem_nil_iff,or_false] at hp
    rcases hp with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
      simp [hzero,emitEnv,LexState.values,Symbolic.read,List.find?,Option.toExcept,u64,u32]
  · refine ⟨_,(by
      simp only [flatCode,block,List.foldr,Rewrite.eq,Rewrite.bin,Rewrite.bits,flatModel,hzero,ite_true,ite_false]
      repeat' first
      | tracked_step
      | solve | simp [flatLocals,storeAtom,emitEnv,LexState.values,emitProtected,
        Symbolic.eval,Symbolic.evalList,Symbolic.read,List.find?,tokenLengths,flatModel,hzero,
        hnref,Nat.mod_eq_of_lt,Ty.accepts,
        show (Width.w32 == Width.w32) = true from rfl,show (Width.w64 == Width.w64) = true from rfl,
        Width.bits,u64,u32,bits_beq,unsigned_eq,Value.asBool,Value.asNat,Option.toExcept,
        Bind.bind,Except.bind,Pure.pure,Except.pure] <;> rfl),?_⟩
    intro pair hp
    simp only [LexState.values,List.mem_cons,List.mem_nil_iff,or_false] at hp
    rcases hp with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
      simp [hzero,emitEnv,LexState.values,Symbolic.read,List.find?,Option.toExcept,u64,u32]


#print axioms flat_exec
end S4Shape.EmitProof
