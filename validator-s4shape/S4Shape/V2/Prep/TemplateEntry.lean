import S4Shape.V2.Prep.TemplateCall
import S4Shape.V2.Prep.ScanEntry
import S4Shape.Callee.HelperRows

-- @ref LLP 0002.003#118-s4-the-route — pair actual two-result template preparations at the original frozen resource precondition.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

theorem template_prepared_pair_of_sync {writes : EntryInput → Config → Addr → Prop}
    (interface : SameInterface q) (lookup : q.function "template_end" = .ok LaserFragment.fn_947)
    (i : Invocation q caller caller P) (paired : Sync writes mutable i c d)
    (source : Source i.af c) (tokens : Tokens i.af c)
    (bufferFormal : Param.buffer ⟨"b","u8",false⟩ ∈ caller.params)
    (tokensFormal : Param.buffer ⟨"toks","Token",true⟩ ∈ caller.params)
    (rank : 1 < callRank caller.name) (footprint : WritableFootprint q i.av (writes i.af i.frozen))
    (arg0 arg1 arg2 dst0 dst1 : Name) (start limit committed scratch slots : Nat)
    (lower : start < limit) (upper : limit ≤ i.af.n) (padding : limit+1 ≤ i.af.n+64)
    (storage : TemplateTail i.af committed scratch slots) (room : limit-start ≤ slots)
    (prefix_ : TokenPrefix i.af c committed) (bd0 bd1 : Binding)
    (read0 : c.frame.read c.state arg0 = .ok (u64 start))
    (read1 : c.frame.read c.state arg1 = .ok (u64 limit))
    (read2 : c.frame.read c.state arg2 = .ok (u64 scratch))
    (destination0 : c.frame.binding dst0 = .ok bd0) (destination1 : c.frame.binding dst1 = .ok bd1)
    (different : dst0 ≠ dst1) (typed0 : bd0.decl.ty = .bool) (typed1 : bd1.decl.ty = .int .w64 .unsigned .size)
    (pending : c.todo = .stmt (.call [dst0,dst1] "template_end"
      [.buffer "b",.value (.local arg0),.value (.local arg1),.value (.local arg2),.buffer "toks"] site) :: restF) :
    ∃ setup : PreparedPair q LaserFragment.fn_947 LaserFragment.fn_947 TemplatePre c d,
      setup.entry.af = i.af ∧ setup.entry.av = i.av ∧ CallerCellsAligned setup ∧
      ∃ tail, setup.frozen.rest = tail ++ i.frozen.todo ∧ setup.variant.rest = tail ++ i.variant.todo ∧
        templateWrites setup.entry.af setup.entry.frozen = TokenRange i.af scratch (limit-start) := by
  obtain ⟨liveF,liveV⟩ := sync_live_frames i paired
  obtain ⟨tail,restEq,pendingV⟩ := sync_call_tasks i paired pending
  obtain ⟨bd0V,destination0V⟩ := sync_binding_exists i paired destination0
  obtain ⟨bd1V,destination1V⟩ := sync_binding_exists i paired destination1
  have declarations : c.frame.bindings.map (·.decl) = d.frame.bindings.map (·.decl) := liveF.shape.trans liveV.shape.symm
  have decl0 : bd0.decl = bd0V.decl := by
    simpa only [destination0,destination0V,Except.map,Except.ok.injEq] using binding_declarations_equal declarations dst0
  have decl1 : bd1.decl = bd1V.decl := by
    simpa only [destination1,destination1V,Except.map,Except.ok.injEq] using binding_declarations_equal declarations dst1
  have type0V : bd0V.decl.ty = .bool := by rw [← decl0]; exact typed0
  have type1V : bd1V.decl.ty = .int .w64 .unsigned .size := by rw [← decl1]; exact typed1
  have rankF : 1 < callRank c.frame.function := by rw [liveF.function]; exact rank
  have rankV : 1 < callRank d.frame.function := by rw [liveV.function]; exact rank
  have ranksF : ∀ saved ∈ c.callers, 1 < callRank saved.frame.function := fun saved member => Nat.lt_trans rank (liveF.callers saved member)
  have ranksV : ∀ saved ∈ d.callers, 1 < callRank saved.frame.function := fun saved member => Nat.lt_trans rank (liveV.callers saved member)
  have sourceV : d.frame.buffer "b" = .ok ⟨"b","b",.source,i.av.source,i.av.n+64,"u8",false⟩ := by
    have same : c.frame.buffer "b" = d.frame.buffer "b" := by
      rw [paired.frozenEffect.1,paired.variantEffect.1]
      exact i.entries.buffers _ bufferFormal
    rw [← same,source.2,i.same.1,i.same.2.2.2.2.1]
  have tokensV : d.frame.buffer "toks" = .ok ⟨"toks","toks",.tokens,i.av.tokens,i.av.tokenCapacity,"Token",true⟩ := by
    have same : c.frame.buffer "toks" = d.frame.buffer "toks" := by
      rw [paired.frozenEffect.1,paired.variantEffect.1]
      exact i.entries.buffers _ tokensFormal
    rw [← same,tokens.2,i.same.2.1,i.same.2.2.2.2.2.1]
  have namesV : distinct (d.frame.buffers.map (·.name)) = true := by
    rw [paired.variantEffect.1]; exact i.entries.variantBufferDistinct
  let parentF := {c with todo := restF}
  let parentV := {d with todo := tail ++ i.variant.todo}
  let baseF := {templateCallee i.af parentF dst0 dst1 start limit scratch with todo := []}
  let baseV := {templateCallee i.av parentV dst0 dst1 start limit scratch with todo := []}
  let frozen : CallSetup lexerS3 LaserFragment.fn_947 c baseF :=
    ⟨[dst0,dst1],"template_end",[.buffer "b",.value (.local arg0),.value (.local arg1),.value (.local arg2),.buffer "toks"],site,restF,pending,rfl,
      template_call_prepared i.af parentF dst0 dst1 arg0 arg1 arg2 start limit scratch destination0 destination1 different typed0 typed1
        read0 read1 read2 source tokens (fun b member => (liveF.bounds b member).1) rankF ranksF⟩
  let variant : CallSetup q LaserFragment.fn_947 d baseV :=
    ⟨[dst0,dst1],"template_end",[.buffer "b",.value (.local arg0),.value (.local arg1),.value (.local arg2),.buffer "toks"],site,
      tail ++ i.variant.todo,pendingV,rfl,
      template_prepare_from_buffers q lookup i.av parentV dst0 dst1 arg0 arg1 arg2 start limit scratch destination0V destination1V different type0V type1V
        ((paired.reads arg0).symm.trans read0) ((paired.reads arg1).symm.trans read1) ((paired.reads arg2).symm.trans read2)
        sourceV tokensV namesV (fun b member => (liveV.bounds b member).1) rankV ranksV⟩
  have readyF : FrameReady LaserFragment.fn_947 baseF := template_ready i.af parentF dst0 dst1 start limit scratch liveF.fresh rankF ranksF
  have readyV : FrameReady LaserFragment.fn_947 baseV := template_ready i.av parentV dst0 dst1 start limit scratch liveV.fresh rankV ranksV
  have inputsF := template_inputs i.af parentF dst0 dst1 start limit scratch
  have inputsV := template_inputs i.av parentV dst0 dst1 start limit scratch
  have pre : TemplatePre i.af baseF :=
    ⟨start,limit,committed,scratch,slots,⟨rfl,readyF⟩,template_source (dst0 := dst0) (dst1 := dst1) source tokens,template_tokens (dst0 := dst0) (dst1 := dst1) source tokens,
      lower,upper,padding,storage,room,template_prefix (dst0 := dst0) (dst1 := dst1) prefix_,inputsF⟩
  have formals : ∀ name ∈ LaserFragment.fn_947.params.flatMap paramNames,
      baseF.frame.read baseF.state name = baseV.frame.read baseV.state name := by
    apply common_inputs_formals inputsF inputsV
    intro name member
    change name ∈ ["start@1450","limit@1463","scratch@1476"] at member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact ⟨u64 start,by simp⟩
    · exact ⟨u64 limit,by simp⟩
    · exact ⟨u64 scratch,by simp⟩
  have buffers : ∀ spec, Param.buffer spec ∈ LaserFragment.fn_947.params → baseF.frame.buffer spec.name = baseV.frame.buffer spec.name := by
    intro spec member
    have named : spec = ⟨"b","u8",false⟩ ∨ spec = ⟨"toks","Token",true⟩ := by simpa [template_params] using member
    rcases named with rfl | rfl
    · change Except.ok (Buffer.mk "b" "b" .source i.af.source (i.af.n+64) "u8" false) = Except.ok (Buffer.mk "b" "b" .source i.av.source (i.av.n+64) "u8" false)
      rw [i.same.1,i.same.2.2.2.2.1]
    · change Except.ok (Buffer.mk "toks" "toks" .tokens i.af.tokens i.af.tokenCapacity "Token" true) = Except.ok (Buffer.mk "toks" "toks" .tokens i.av.tokens i.av.tokenCapacity "Token" true)
      rw [i.same.2.1,i.same.2.2.2.2.2.1]
  let map := suspended_cell_map_of_sync i paired
  let entries := scalar_entry_of_sync interface i paired frozen variant (by rfl) lookup (by rfl) readyF readyV rfl formals buffers map
  let setup := preparedPair_of_entries interface i paired frozen variant pre entries footprint
  refine ⟨setup,rfl,rfl,?_,tail,restEq,rfl,?_⟩
  · intro name b e source target
    exact map.named name b e source target
  · have inputBound : i.af.n ≤ 16777214 := source.1.1.1
    have startValue : localNat baseF "start@1450" = start := by
      have read : baseF.frame.read baseF.state "start@1450" = .ok (u64 start) := inputsF ("start@1450",u64 start) (by simp)
      simp only [localNat,read,u64]
      exact Nat.mod_eq_of_lt (by omega)
    have limitValue : localNat baseF "limit@1463" = limit := by
      have read : baseF.frame.read baseF.state "limit@1463" = .ok (u64 limit) := inputsF ("limit@1463",u64 limit) (by simp)
      simp only [localNat,read,u64]
      exact Nat.mod_eq_of_lt (by omega)
    have scratchValue : localNat baseF "scratch@1476" = scratch := by
      have read : baseF.frame.read baseF.state "scratch@1476" = .ok (u64 scratch) := inputsF ("scratch@1476",u64 scratch) (by simp)
      simp only [localNat,read,u64]
      exact Nat.mod_eq_of_lt (by have := storage.2.1; have := storage.2.2; omega)
    change templateWrites i.af baseF = _
    simp only [templateWrites,startValue,limitValue,scratchValue]

#print axioms template_prepared_pair_of_sync
end S4Shape.Callee
