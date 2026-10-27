import S6.TemplateFullFrames

-- @ref LLP 0002.003.001#8-the-s6-pilot — complete record updates for the shared effect relation.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem depth_store_read_full (a : EntryInput) (s : State) (i : Nat) (depth : BitVec 32) (site : Site)
    (hn : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (hi : i < a.tokenCapacity) :
    readToken (storedState s (tokenBuffer a) (tokenField "start" 0) (tokenAddress a i 0)
      (.bits .w32 depth) site).mem a.tokens i = {readToken s.mem a.tokens i with start := depth} := by
  have foreign (off : Nat) (lo : 4 ≤ off) (upper : off ≤ 12) :
      (s.mem.writeLE (tokenAddress a i 0) 4 depth).readLE (tokenAddress a i off) 4 =
        s.mem.readLE (tokenAddress a i off) 4 := by
    apply Validator.Lower.FragmentV1.readLE_writeLE_frame
    intro j hj k hk
    exact token_fields_disjoint hn hi upper (by decide) (Or.inr lo) j k hj hk
  have off4 : tokenAddress a i 4 = tokenAddress a i 0+(4 : Addr) := token_address_offset a i 4
  have off8 : tokenAddress a i 8 = tokenAddress a i 0+(8 : Addr) := token_address_offset a i 8
  have off12 : tokenAddress a i 12 = tokenAddress a i 0+(12 : Addr) := token_address_offset a i 12
  simp only [storedState,recordAccess,State.markInitialized,readToken,Value.write,Width.bits,
    BitVec.setWidth_eq,← token_address_base,← off4,← off8,← off12]
  rw [Validator.Lower.FragmentV1.readLE_writeLE s.mem (tokenAddress a i 0) 4 depth (by decide)]
  congr 1
  · exact foreign 4 (by decide) (by decide)
  · exact foreign 8 (by decide) (by decide)
  · exact foreign 12 (by decide) (by decide)

/-- All three frame call sites can use the same exact-effect summary. -/
theorem call_frame_exact (tokens : Tokens a c) (live : Live c)
    (tail : TemplateTail a committed scratch slots) (hlo : scratch ≤ index) (hhi : index < scratch+slots)
    (prefixTokens : TokenPrefix a c committed)
    (arg1 arg2 : Name) (ba1 ba2 : Binding) (site : Site)
    (harg1 : c.frame.binding arg1 = .ok ba1) (hread1 : c.frame.read c.state arg1 = .ok (u64 index))
    (harg2 : c.frame.binding arg2 = .ok ba2) (hread2 : c.frame.read c.state arg2 = .ok (.bits .w32 depth)) :
    ∃ t, Checked lexerS3 a (.call [] "frame" [.buffer "toks",.value (.local arg1),.value (.local arg2)] site) c .normal [] t ∧
      t.frame = c.frame ∧ AllocEffect lexerS3 a readonly (TokenRange a index 1) c.frame c.state t.state ∧
      t.state.mem = (frameModel a c.state index depth).mem ∧
      t.state.initialized = (frameModel a c.state index depth).initialized ∧
      Initialized t a.tokens (16*index) 16 ∧ readToken t.state.mem a.tokens index = ⟨depth,0,0,0⟩ := by
  obtain ⟨t,path,frame,effect,initialized,read,_⟩ := call_frame (readonly := readonly) tokens live tail hlo hhi prefixTokens
    arg1 arg2 ba1 ba2 site harg1 hread1 harg2 hread2
  have hi : index < a.tokenCapacity := by have cap := tail.2.1; omega
  have modelEffect : ByteEffect (TokenRange a index 1) c.state (frameModel a c.state index depth) :=
    storeToken_effect (token_nowrap tokens) hi
  have modelRead : readToken (frameModel a c.state index depth).mem a.tokens index = ⟨depth,0,0,0⟩ :=
    storeToken_read (token_nowrap tokens) hi
  have exactHeap := token_effect_ext a c.state t.state (frameModel a c.state index depth) index
    effect.bytes modelEffect (read.trans modelRead.symm) initialized
    (storeToken_initialized (token_nowrap tokens) hi)
  exact ⟨t,path,frame,effect,exactHeap.1,exactHeap.2,initialized,read⟩

#print axioms depth_store_read_full
#print axioms call_frame_exact
end S6.Pilot
