import S4Shape.V2.Prep.EmitEntry
import S4Shape.V2.Prep.ScanEntry
import S4Shape.V2.Prep.SiteData
import S4Shape.Callee.Lite

-- @ref LLP 0002.003#118-s4-the-route — close emit and scan prepared-site policies from frozen call resources and footprint inclusion.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384

theorem token_subrange (lower : first ≤ child) (upper : child+used ≤ first+count) :
    ∀ addr, TokenRange a child used addr → TokenRange a first count addr := by
  intro addr inside
  dsimp [TokenRange,ByteRange] at inside ⊢
  constructor <;> omega

def compactEmitRow : Row := ⟨LaserFragment.fn_933,V2.shapeEmit,EmitPre,emitWrites,["s@989.ntok"]⟩

theorem emit_site_data {writes : EntryInput → Config → Addr → Prop}
    (parent : EmitParent) (interface : SameInterface q) (lookup : q.function "emit" = .ok V2.shapeEmit)
    (i : Invocation q parent.fn parent.fn P) (paired : Sync writes mutable i c d)
    (footprint : WritableFootprint q i.av (writes i.af i.frozen))
    (mutableNtok : parent = .scan → "s@1319.ntok" ∈ mutable)
    (s : LexState) (kind begin finish col available : Nat)
    (tokens : Tokens i.af c) (bounded : s.Bounded i.af) (prefix_ : TokenPrefix i.af c s.ntok)
    (credit : Credit i.af s.ntok available) (kindBound : kind ≤ 41) (ordered : begin ≤ finish)
    (finishBound : finish ≤ i.af.n) (colLower : 1 ≤ col) (colUpper : col+(finish-begin) ≤ i.af.n+1)
    (space : s.nref = 0 → 1 ≤ available) (stateInputs : Inputs c (s.values parent.stem))
    (arg0 arg1 arg2 arg3 : Name)
    (read0 : c.frame.read c.state arg0 = .ok (u32 kind))
    (read1 : c.frame.read c.state arg1 = .ok (u64 begin))
    (read2 : c.frame.read c.state arg2 = .ok (u64 finish))
    (read3 : c.frame.read c.state arg3 = .ok (u64 col))
    (pending : c.todo = .stmt (.call [] "emit" [.buffer "toks",.value (.local arg0),.value (.local arg1),
      .value (.local arg2),.value (.local arg3),.inout (LexState.names parent.stem)] site) :: rest)
    (tail : List Task) (nonempty : tail ≠ []) (restEq : rest = tail ++ i.frozen.todo)
    (covered : ∀ addr, TokenRange i.af s.ntok (if s.nref = 0 then 1 else 0) addr → writes i.af i.frozen addr) :
    PreparedSiteData i compactEmitRow writes mutable c d := by
  obtain ⟨setup,sameF,sameV,aligned,tail',restF,restV,forwardF,forwardV,writesEq⟩ :=
    emit_prepared_pair_of_sync parent interface lookup i paired footprint s kind begin finish col available tokens bounded prefix_ credit
      kindBound ordered finishBound colLower colUpper space stateInputs arg0 arg1 arg2 arg3 read0 read1 read2 read3 pending
  have source := setup.frozen.head_eq pending
  obtain ⟨tailV,_,pendingV⟩ := sync_call_tasks i paired pending
  have target := setup.variant.head_eq pendingV
  have sameTail : tail' = tail := List.append_cancel_right (restF.symm.trans (source.2.2.2.2.trans restEq))
  subst tail'
  have lookupF : lexerS3.function setup.frozen.name = .ok LaserFragment.fn_933 := by rw [source.2.1]; rfl
  have lookupV : q.function setup.variant.name = .ok V2.shapeEmit := by rw [target.2.1]; exact lookup
  obtain ⟨liveF,liveV⟩ := sync_live_frames i paired
  have policyF := emit_readonly_policy parent setup.frozen lookupF liveF i.entries.frozenReady paired.frozenEffect.1 source.1 forwardF rfl mutableNtok
  have policyV := emit_readonly_policy parent setup.variant lookupV liveV i.entries.variantReady paired.variantEffect.1 target.1 forwardV rfl mutableNtok
  refine ⟨setup,sameF,sameV,aligned,rfl,tail,nonempty,restF,restV,policyF,policyV,?_⟩
  intro addr written
  change emitWrites setup.entry.af setup.entry.frozen addr at written
  rw [writesEq] at written
  exact covered addr written

theorem root_scan_site_data
    (interface : SameInterface q) (lookup : q.function "scan_line" = .ok LaserFragment.fn_934)
    (i : Invocation q LaserFragment.fn_935 LaserFragment.fn_935 RootPre)
    (paired : Sync (fun a _ => rootWrites a) [] i c d)
    (s : LexState) (start finish available : Nat) (ready : ScanReady i.af c s start finish available)
    (stateInputs : Inputs c (s.values "s@5117")) (badRead : c.frame.read c.state "bad_col@6782" = .ok (u32 1))
    (endRead : c.frame.read c.state "$callArgument265" = .ok (u64 finish))
    (startRead : c.frame.read c.state "$callArgument266" = .ok (u64 start))
    (pending : c.todo = .stmt (RootSplit.IndentScan.scanStatement site) :: rest)
    (tail : List Task) (nonempty : tail ≠ []) (restEq : rest = tail ++ i.frozen.todo) :
    PreparedSiteData i Lite.scanRow (fun a _ => rootWrites a) [] c d := by
  obtain ⟨setup,sameF,sameV,aligned,tail',restF,restV,forwardF,forwardV,writesEq⟩ :=
    scan_prepared_pair_of_sync interface lookup i paired s start finish available ready stateInputs badRead endRead startRead pending
  have source := setup.frozen.head_eq pending
  obtain ⟨tailV,_,pendingV⟩ := sync_call_tasks i paired pending
  have target := setup.variant.head_eq pendingV
  have sameTail : tail' = tail := List.append_cancel_right (restF.symm.trans (source.2.2.2.2.trans restEq))
  subst tail'
  have lookupF : lexerS3.function setup.frozen.name = .ok LaserFragment.fn_934 := by rw [source.2.1]; rfl
  have lookupV : q.function setup.variant.name = .ok LaserFragment.fn_934 := by rw [target.2.1]; exact lookup
  obtain ⟨liveF,liveV⟩ := sync_live_frames i paired
  have destinations : ∀ formal ∈ LaserFragment.fn_935.params.flatMap paramNames, formal ∉ [] → formal ∉ ["$callResult267"] := by
    intro formal member _
    change formal ∈ ["n@4773","tok_cap@4807"] at member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl <;> decide
  have policyF : ReadonlyPolicy setup.frozen LaserFragment.fn_935 [] scanMutable := by
    apply readonlyPolicy_of_forwarded setup.frozen lookupF liveF setup.frozen.bindings
    · rw [paired.frozenEffect.1]; exact frameReady_formal_bindings i.entries.frozenReady
    · intro formal member readonly; rw [source.1]; exact destinations formal member readonly
    · exact forwardF
  have policyV : ReadonlyPolicy setup.variant LaserFragment.fn_935 [] scanMutable := by
    apply readonlyPolicy_of_forwarded setup.variant lookupV liveV setup.variant.bindings
    · rw [paired.variantEffect.1]; exact frameReady_formal_bindings i.entries.variantReady
    · intro formal member readonly; rw [target.1]; exact destinations formal member readonly
    · exact forwardV
  refine ⟨setup,sameF,sameV,aligned,rfl,tail,nonempty,restF,restV,policyF,policyV,?_⟩
  intro addr written
  change scanWritesFor setup.entry.af setup.entry.frozen addr at written
  rw [writesEq] at written
  apply Or.inl
  apply token_subrange (first := 0) (Nat.zero_le _) _ addr written
  obtain ⟨_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,credit,room⟩ := ready
  have paid := credit.1
  omega

#print axioms emit_site_data
#print axioms root_scan_site_data
end S4Shape.Callee
