import S4Homes.R4.SyntaxResolution

/-!
[observed] Adapted from `validator/Validator/Lower/FragmentV1/Simulation/Boundary/Context.lean`; S3 source stays unchanged.
[inferred] Root context metadata reuses S3's lookup/type lemmas, after
inverting the actual configured lowerFunctionState rather than a certificate.
-- @ref LLP 0002.003#118-s4-the-route — connect raw entry to the nozero compiler.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4.Syntax
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Boundary (EntryHomes function_member frame_find function_name
  descriptor_exists staticFrame_names home_typed lift_error)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem lift_error (error : CompileError) :
    (liftM (Except.error error : LowerM α) : Build α) = fun _ => .error error := rfl

theorem lowerFunction_lookups (p : Program) (candidate : AllocationCandidate) (fn : Function)
    (fresh : Nat) (output : BuildState)
    (h : lowerFunctionState nozeroWide p candidate fn fresh = .ok output) :
    ∃ frame types, candidate.frames.find? (·.function == fn.name) = some frame ∧
      staticFrame p fn = .ok types := by
  cases hf : candidate.frames.find? (·.function == fn.name) with
  | none =>
    simp [lowerFunctionState, lowerFunction, hf, requireSome, StateT.run, StateT.bind,
      lift_error, lift_ok, bind, Except.bind] at h
  | some frame =>
    cases ht : staticFrame p fn with
    | error e =>
      simp [lowerFunctionState, lowerFunction, hf, requireSome, fromIR, ht, Except.mapError,
        StateT.run, StateT.bind, lift_error, lift_ok, pure, StateT.pure, Except.pure, bind, Except.bind] at h
    | ok types => exact ⟨frame,types,rfl,rfl⟩

theorem root_parts (p : Program) (candidate : AllocationCandidate) (symbolic : BuildState)
    (lowered : S4Homes.lowerProgram nozeroWide p candidate = .ok symbolic) :
    ∃ root head tail, p.function p.entry.function = .ok root ∧
      lowerFunctionState nozeroWide p candidate root 0 = .ok head ∧
      S4Homes.lowerFunctions nozeroWide p candidate
        (p.functions.filter (fun fn => fn.name != p.entry.function)) head.fresh = .ok tail ∧
      appendFunction head tail = symbolic := by
  unfold S4Homes.lowerProgram at lowered
  cases hf : p.function p.entry.function with
  | error e => simp [fromIR,hf,Except.mapError,bind,Except.bind] at lowered
  | ok root =>
    simp only [fromIR,hf,Except.mapError,bind,Except.bind] at lowered
    rw [S4Homes.lowerFunctions] at lowered
    obtain ⟨head, hh, lowered⟩ := bind_ok _ _ _ lowered
    obtain ⟨tail, ht, lowered⟩ := bind_ok _ _ _ lowered
    exact ⟨root,head,tail,rfl,hh,ht,Except.ok.inj lowered⟩

theorem static_entry_context (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : R4.Static p candidate image) (resolvedSyntax : ResolvedSyntax p candidate image) (shape : EntryShape p) :
    ∃ ctx : S4Homes.Context, ∃ homes : EntryHomes (metadata ctx),
      ctx.options = nozeroWide ∧
      ctx.program = p ∧ ctx.allocation = candidate ∧
      p.function p.entry.function = .ok ctx.fn ∧ ctx.fn.name = p.entry.function ∧
      ctx.frame ∈ image.allocation.frames ∧ ctx.frame.function = ctx.fn.name ∧
      candidate.frames.find? (·.function == ctx.fn.name) = some ctx.frame ∧
      staticFrame p ctx.fn = .ok ctx.types ∧
      ctx.locations = ctx.frame.homes.foldl (fun map home => map.insert home.name home) {} ∧
      ctx.fn.params = [.buffer ⟨ctx.program.entry.source,"u8",false⟩,
        .value ctx.program.entry.logicalLength, .buffer ⟨ctx.program.entry.tokens,"Token",true⟩,
        .value ctx.program.entry.tokenCapacity, .buffer ⟨ctx.program.entry.refusals,"Refusal",true⟩,
        .buffer ⟨ctx.program.entry.levels,"Level",true⟩, .buffer ⟨ctx.program.entry.saved,"Level",true⟩] ∧
      homes.logicalLength.ty = .int .w64 .unsigned .size ∧
      homes.tokenCapacity.ty = .int .w64 .unsigned .size := by
  obtain ⟨fn, head, _, hf, hhead, _, _⟩ := root_parts p candidate resolvedSyntax.symbolic resolvedSyntax.lowered
  obtain ⟨frame, types, hfind, htypes⟩ := lowerFunction_lookups p candidate fn 0 head hhead
  have hname := function_name p p.entry.function fn hf
  obtain ⟨hmember, hframeName⟩ := frame_find candidate fn frame hfind
  have himage : frame ∈ image.allocation.frames := by simpa only [h.allocationIdentity] using hmember
  obtain ⟨_, _, hframes, _⟩ := h.allocation
  obtain ⟨_, _, _, _, _, _, _, hfunctions, _, _⟩ := hframes frame himage
  obtain ⟨hhomes, hdescriptors, hhomeDecl, _, _⟩ :=
    hfunctions fn (function_member p p.entry.function fn hf) hframeName.symm
  have hshape := shape
  simp only [EntryShape, hf] at hshape
  have hdesc : frame.descriptors.map (·.name) =
      [p.entry.source,p.entry.tokens,p.entry.refusals,p.entry.levels,p.entry.saved] := by
    simpa only [hshape.1, List.filterMap_cons, List.filterMap_nil] using hdescriptors
  obtain ⟨source,hs⟩ := descriptor_exists frame p.entry.source (by rw [hdesc]; simp)
  obtain ⟨tokens,ht⟩ := descriptor_exists frame p.entry.tokens (by rw [hdesc]; simp)
  obtain ⟨refusals,hr⟩ := descriptor_exists frame p.entry.refusals (by rw [hdesc]; simp)
  obtain ⟨levels,hl⟩ := descriptor_exists frame p.entry.levels (by rw [hdesc]; simp)
  obtain ⟨saved,hv⟩ := descriptor_exists frame p.entry.saved (by rw [hdesc]; simp)
  have hd := staticFrame_names p fn types htypes
  have hdecl : ∀ home ∈ frame.homes, ∃ decl ∈ fn.locals, home.name = decl.name ∧ home.ty = decl.ty :=
    fun home hm => (hhomeDecl home hm).2.1
  obtain ⟨logicalLength,hn,hnty⟩ := home_typed fn frame p.entry.logicalLength _ hd hhomes hdecl hshape.2.2.1
  obtain ⟨tokenCapacity,hc,hcty⟩ := home_typed fn frame p.entry.tokenCapacity _ hd hhomes hdecl hshape.2.2.2
  let ctx : S4Homes.Context := ⟨nozeroWide,p,candidate,fn,frame,types,
    frame.homes.foldl (fun map home => map.insert home.name home) {}⟩
  let homes : EntryHomes (metadata ctx) := {
    source, tokens, refusals, levels, saved, logicalLength, tokenCapacity
    sourceLookup := hs, tokensLookup := ht, refusalsLookup := hr, levelsLookup := hl,
    savedLookup := hv, logicalLengthLookup := hn, tokenCapacityLookup := hc }
  exact ⟨ctx,homes,rfl,rfl,rfl,hf,hname,himage,hframeName,hfind,htypes,rfl,hshape.1,hnty,hcty⟩

#print axioms root_parts
#print axioms static_entry_context
end Validator.Lower.FragmentV1.S4Homes.R4.Syntax
