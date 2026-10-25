import Validator.Lower.FragmentV1.Simulation.Boundary.Certificate
import Validator.Lower.FragmentV1.Simulation.Boundary.EntrySource
import Validator.Lower.FragmentV1.Simulation.Boundary.Prologue

/-!
[inferred] Recover the root allocation and typing context from successful
certificate computation. None of these hypotheses asserts execution behavior.
-- @ref LLP 0002.003#34-producers — recover the actual checked builder context for ingress.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 Certificate
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem lift_error (error : CompileError) :
    (liftM (Except.error error : LowerM α) : Build α) = fun _ => .error error := rfl

theorem lowerFunction_lookups (p : Program) (candidate : AllocationCandidate) (fn : Function)
    (fresh : Nat) (output : BuildState)
    (h : lowerFunctionState p candidate fn fresh = .ok output) :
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

theorem function_member (p : Program) (name : Name) (fn : Function)
    (h : p.function name = .ok fn) : fn ∈ p.functions := by
  unfold Program.function at h
  cases hf : p.functions.find? (·.name == name) with
  | none => simp [hf, Option.toExcept] at h
  | some actual =>
    have he : actual = fn := by simpa [hf, Option.toExcept] using h
    subst actual
    exact List.mem_of_find?_eq_some hf

theorem frame_find (candidate : AllocationCandidate) (fn : Function) (frame : FunctionFrame)
    (h : candidate.frames.find? (·.function == fn.name) = some frame) :
    frame ∈ candidate.frames ∧ frame.function = fn.name := by
  exact ⟨List.mem_of_find?_eq_some h,
    of_decide_eq_true (@List.find?_some FunctionFrame (fun f => f.function == fn.name) frame candidate.frames h)⟩

theorem allocateFrame_names (fn : Function) (s : State) (pair : Frame × State)
    (h : allocateFrame fn s = .ok pair) : distinct (fn.locals.map (·.name)) = true := by
  cases hn : distinct (fn.locals.map (·.name)) with
  | false => simp [allocateFrame, hn, bind, Except.bind] at h
  | true => rfl

theorem staticFrame_names (p : Program) (fn : Function) (types : Frame)
    (h : staticFrame p fn = .ok types) : (fn.locals.map (·.name)).Nodup := by
  unfold staticFrame at h
  cases ha : allocateFrame fn {mem := fun _ => (0#8),initialized := fun _ => false} with
  | error e => simp [ha, bind, Except.bind] at h
  | ok pair => exact Hoare.distinct_nodup (allocateFrame_names fn _ pair ha)

theorem find_named {α : Type} (xs : List α) (key : α → Name) (name : Name)
    (h : name ∈ xs.map key) : ∃ value, xs.find? (fun value => key value == name) = some value := by
  cases hf : xs.find? (fun value => key value == name) with
  | none =>
    obtain ⟨value,hv,he⟩ := List.mem_map.mp h
    have hall := List.find?_eq_none.mp hf value hv
    simp [he] at hall
  | some value => exact ⟨value,rfl⟩

theorem descriptor_exists (frame : FunctionFrame) (name : Name)
    (h : name ∈ frame.descriptors.map (·.name)) :
    ∃ home, descriptor frame name = .ok home := by
  obtain ⟨home,hf⟩ := find_named frame.descriptors (·.name) name h
  exact ⟨home,by simp [descriptor,requireSome,hf]⟩

theorem home_typed (fn : Function) (frame : FunctionFrame) (name : Name) (ty : Ty)
    (hn : (fn.locals.map (·.name)).Nodup)
    (hmap : frame.homes.map (·.name) = fn.locals.map (·.name))
    (hdecl : ∀ home ∈ frame.homes, ∃ decl ∈ fn.locals, home.name = decl.name ∧ home.ty = decl.ty)
    (hfind : (fn.locals.find? (·.name == name)).map (·.ty) = some ty) :
    ∃ location, home frame name = .ok location ∧ location.ty = ty := by
  cases hd : fn.locals.find? (·.name == name) with
  | none => simp [hd] at hfind
  | some decl =>
    have hty : decl.ty = ty := by simpa [hd] using hfind
    have hm : decl ∈ fn.locals := List.mem_of_find?_eq_some hd
    have hname : decl.name = name :=
      of_decide_eq_true (@List.find?_some Local (fun d => d.name == name) decl fn.locals hd)
    have hex : name ∈ frame.homes.map (·.name) := by
      rw [hmap]
      exact List.mem_map.mpr ⟨decl,hm,hname⟩
    obtain ⟨location,hl⟩ := find_named frame.homes (·.name) name hex
    have hlm : location ∈ frame.homes := List.mem_of_find?_eq_some hl
    have hln : location.name = name :=
      of_decide_eq_true (@List.find?_some Home (fun h => h.name == name) location frame.homes hl)
    obtain ⟨actual,ha,han,hat⟩ := hdecl location hlm
    have same : actual = decl := Hoare.member_eq_of_key hn ha hm (han.symm.trans (hln.trans hname.symm))
    refine ⟨location,by simp [home,requireSome,hl],?_⟩
    exact hat.trans ((congrArg Local.ty same).trans hty)

theorem static_entry_context (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) :
    ∃ ctx : Context, ∃ homes : EntryHomes ctx,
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
  obtain ⟨fn, head, _, _, hf, hhead, _⟩ := static_parts p candidate image h
  obtain ⟨frame, types, hfind, htypes⟩ := lowerFunction_lookups p candidate fn 0 head hhead
  have hname := function_name p p.entry.function fn hf
  obtain ⟨hmember, hframeName⟩ := frame_find candidate fn frame hfind
  have himage : frame ∈ image.allocation.frames := by simpa only [h.allocationIdentity] using hmember
  obtain ⟨_, _, hframes, _⟩ := h.allocation
  obtain ⟨_, _, _, _, _, _, _, hfunctions, _, _⟩ := hframes frame himage
  obtain ⟨hhomes, hdescriptors, hhomeDecl, _, _⟩ :=
    hfunctions fn (function_member p p.entry.function fn hf) hframeName.symm
  have hshape := h.certificate.2.2.1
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
  let ctx : Context := ⟨p,candidate,fn,frame,types,
    frame.homes.foldl (fun map home => map.insert home.name home) {}⟩
  let homes : EntryHomes ctx := {
    source, tokens, refusals, levels, saved, logicalLength, tokenCapacity
    sourceLookup := hs, tokensLookup := ht, refusalsLookup := hr, levelsLookup := hl,
    savedLookup := hv, logicalLengthLookup := hn, tokenCapacityLookup := hc }
  exact ⟨ctx,homes,rfl,rfl,hf,hname,himage,hframeName,hfind,htypes,rfl,hshape.1,hnty,hcty⟩

#print axioms lowerFunction_lookups
#print axioms home_typed
#print axioms static_entry_context
end Validator.Lower.FragmentV1.Simulation.Boundary
