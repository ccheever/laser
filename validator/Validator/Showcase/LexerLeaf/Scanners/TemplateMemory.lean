import Validator.Showcase.LexerLeaf.Scanners.TemplateDepths

/-!
[inferred] Initialized token-depth reads and single-field stores retain checked addresses.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — template top reads and bounded brace updates.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
open Validator.Lower
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {c : Config} {i : Nat} {idx : Expr}

theorem token_start_read (tokens : Tokens a c) (hi : i < a.tokenCapacity)
    (initialized : Initialized c a.tokens (16*i) 16)
    (evaluated : (FragmentV1.eval c.frame c.state idx >>= Value.asNat) = .ok i) (site : Site) :
    accessAddress lexerS3 c.frame c.state "toks" idx "start" false =
      .ok (tokenBuffer a,tokenField "start" 0,tokenAddress a i 0,true) ∧
    AccessAllowed lexerS3 a c.state ⟨"toks",.tokens,false,tokenAddress a i 0,4,site⟩ := by
  have nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64 := token_nowrap tokens
  have align : a.tokens.toNat % 4 = 0 :=
    (tokens.1.1.2.2.2.2.2.2.1 _ (tokenRegion_member a)).2.2
  have address : (tokenAddress a i 0).toNat = a.tokens.toNat+16*i := by
    simpa [Nat.mul_comm] using token_address_nat (i := i) (off := 0) nowrap hi (by omega)
  have init : ∀ j, j < 4 → c.state.initialized (tokenAddress a i 0+BitVec.ofNat 64 j) = true := by
    intro j hj
    have he : tokenAddress a i 0+BitVec.ofNat 64 j = a.tokens+BitVec.ofNat 64 (16*i+j) := by
      rw [token_address_base]
      simp only [BitVec.ofNat_add,BitVec.add_assoc]
    rw [he]
    exact initialized j (by omega)
  have range : initializedRange c.state (tokenAddress a i 0) 4 = true := by
    apply List.all_eq_true.mpr
    intro j hj
    exact init j (List.mem_range.mp hj)
  constructor
  · cases ev : FragmentV1.eval c.frame c.state idx with
    | error msg => simp [ev,Bind.bind,Except.bind] at evaluated
    | ok v =>
      have hv : v.asNat = .ok i := by simpa only [ev,Bind.bind,Except.bind] using evaluated
      simp only [accessAddress,tokens.2,show lexerS3.layout "Token" = .ok tokenLayout from rfl,
        show tokenLayout.valid = true from rfl,Bool.not_true,Bool.false_eq_true,↓reduceIte,
        show tokenLayout.fields.find? (·.name == "start") = some (tokenField "start" 0) from rfl,
        Option.toExcept,ev,hv,Bind.bind,Except.bind,Pure.pure,Except.pure]
      simp [tokenLayout,tokenField,tokenBuffer,tokenAddress,Ty.bytes,Width.bits,hi,nowrap,align,
        show a.tokens.toNat+i*16+4 ≤ 2^64 from by omega,range]
      simpa only [tokenAddress,Nat.add_zero] using range
  · refine ⟨tokenRegion a,tokenRegion_member a,rfl,rfl,nowrap,?_,?_,?_⟩
    · simp only [tokenRegion,address]; omega
    · simp only [tokenRegion,address]; omega
    · exact init

theorem token_start_value (a : EntryInput) (m : Mem) (i : Nat) :
    (tokenField "start" 0).ty.read m (tokenAddress a i 0) = .bits .w32 (readToken m a.tokens i).start := by
  rw [token_address_base]
  rfl

theorem depth_store_byte (a : EntryInput) (s : State) (i : Nat) (depth : BitVec 32) (site : Site)
    (hn : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (hi : i < a.tokenCapacity) :
    ByteEffect (TokenRange a i 1) s
      (storedState s (tokenBuffer a) (tokenField "start" 0) (tokenAddress a i 0) (.bits .w32 depth) site) := by
  have address := token_address_nat (i := i) (off := 0) hn hi (by omega)
  apply ByteEffect.store s (tokenBuffer a) (tokenField "start" 0) (tokenAddress a i 0) (.bits .w32 depth) site rfl
  · simp only [tokenField,Ty.bytes,Width.bits,address]; omega
  · intro x hlo hhi
    simp only [tokenField,Ty.bytes,Width.bits,address] at hlo hhi
    exact ⟨by omega,by omega⟩

theorem depth_store_read (a : EntryInput) (s : State) (i : Nat) (depth : BitVec 32) (site : Site) :
    (readToken (storedState s (tokenBuffer a) (tokenField "start" 0) (tokenAddress a i 0)
      (.bits .w32 depth) site).mem a.tokens i).start = depth := by
  simp only [storedState,recordAccess,State.markInitialized,readToken,Value.write,Width.bits,BitVec.setWidth_eq]
  rw [← token_address_base]
  exact Validator.Lower.FragmentV1.readLE_writeLE s.mem (tokenAddress a i 0) 4 depth (by decide)

#print axioms token_start_read
#print axioms depth_store_read
end Validator.Showcase.FragmentV1.Lexer.Scanners
