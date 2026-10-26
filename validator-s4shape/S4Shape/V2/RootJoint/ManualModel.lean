import S4Shape.V2.RootJoint.ManualExec
import S4Shape.V2.RootMemory.Observation

-- @ref LLP 0002.003#118-s4-the-route — public token bytes determine the saved last-token fields and both identical newline store models.
namespace S4Shape.V2.RootJoint.SnapshotCopy.Declaration
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open RootMemory RootSplit Snapshot Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem token_initialized_equal (tokens : Tokens a geometry) (same : PublicEqual (Public a) c d)
    (inside : i < a.tokenCapacity) (fit : off+width ≤ 16) :
    initializedRange c.state (Simple.tokenAddress a i off) width = initializedRange d.state (Simple.tokenAddress a i off) width := by
  have nowrap := Simple.token_nowrap tokens
  have bits : ∀ j, j < width → c.state.initialized (Simple.tokenAddress a i off+BitVec.ofNat 64 j) =
      d.state.initialized (Simple.tokenAddress a i off+BitVec.ofNat 64 j) := by
    intro j bound
    have visible := RootMemory.public_offset (RootMemory.token_member a)
      (by change BufferRole.tokens ≠ .frames; decide) (by change "toks" ≠ "$image"; decide)
      nowrap (16*i+off+j) (by change 16*i+off+j < a.tokenCapacity*16; omega)
    apply (same _ _).2
    rw [Simple.token_address_offset,Simple.token_address_base]
    simpa only [RootMemory.tokenRegion,BitVec.ofNat_add,BitVec.add_assoc,Nat.add_assoc] using visible
  unfold initializedRange
  apply Bool.eq_iff_iff.mpr
  simp only [List.all_eq_true]
  constructor
  · intro initialized j member; rw [←bits j (List.mem_range.mp member)]; exact initialized j member
  · intro initialized j member; rw [bits j (List.mem_range.mp member)]; exact initialized j member

theorem token_stores_equal (same : PublicEqual (Public a) c d) (i : Nat) (token : Token)
    (site0 site1 site2 site3 : Site) :
    PublicEqual (Public a) {c with state := Simple.storeToken a c.state i token site0 site1 site2 site3}
      {d with state := Simple.storeToken a d.state i token site0 site1 site2 site3} := by
  have first := StoreLockstep.store_public_equal same (Simple.tokenBuffer a) (Simple.tokenBuffer a)
    (Simple.tokenField "start" 0) (Simple.tokenAddress a i 0) (.bits .w32 token.start) site0 site0
  have second := StoreLockstep.store_public_equal first (Simple.tokenBuffer a) (Simple.tokenBuffer a)
    (Simple.tokenField "end" 4) (Simple.tokenAddress a i 4) (.bits .w32 token.finish) site1 site1
  have third := StoreLockstep.store_public_equal second (Simple.tokenBuffer a) (Simple.tokenBuffer a)
    (Simple.tokenField "line" 8) (Simple.tokenAddress a i 8) (.bits .w32 token.line) site2 site2
  have fourth := StoreLockstep.store_public_equal third (Simple.tokenBuffer a) (Simple.tokenBuffer a)
    (Simple.tokenField "col_kind" 12) (Simple.tokenAddress a i 12) (.bits .w32 token.colKind) site3 site3
  exact fourth

theorem manual_models_equal (same : PublicEqual (Public a) c d) (count : Nat) (last : Token) :
    PublicEqual (Public a) {c with state := manualModel a c.state count last} {d with state := manualModel a d.state count last} := by
  have read : PublicEqual (Public a) {c with state := manualRead a c.state (count-1)} {d with state := manualRead a d.state (count-1)} := same
  exact token_stores_equal read count (recoveredToken last) _ _ _ _

#print axioms token_initialized_equal
#print axioms manual_models_equal
end S4Shape.V2.RootJoint.SnapshotCopy.Declaration
