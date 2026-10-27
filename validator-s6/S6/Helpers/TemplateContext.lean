import S6.Helpers.TemplateReplay

-- @ref LLP 0002.003.001#8-the-s6-pilot — actual template reservations and full program/layout environment.
namespace S6.Pilot.ScopeTemplate
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Simple Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

def layouts := fullLayouts
def templateProgram := fullProgram

def ReservationsSafe (ctx : Surface.Context) : Prop :=
  ctx.reservations.any (fun r => r.1 == "toks") = false ∧
  ctx.reservations.any (fun r => r.1 == "b" && r.2) = false

structure TemplateSourceHeader (a : EntryInput) (ir : Config) (ctx : Surface.Context)
    (start limit scratch frames cursor : Nat) : Prop where
  inputs : SourceInputs ctx (templateSourceValues start limit scratch frames cursor)
  source : ctx.buffer "b" = .ok (sourceBuffer a)
  tokens : ctx.buffer "toks" = .ok (tokenBuffer a)
  unreserved : ReservationsSafe ctx
  memory : ctx.heap.mem = ir.state.mem
  initialized : ctx.heap.initialized = ir.state.initialized

variable {a : EntryInput} {ir : Config} {ctx : Surface.Context}
variable {start limit scratch frames cursor : Nat}

theorem template_read_start (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor) :
    ctx.read "start" = .ok (Val.nat .size start) := h.inputs ("start",Val.nat .size start) (by simp [templateSourceValues])
theorem template_read_limit (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor) :
    ctx.read "limit" = .ok (Val.nat .size limit) := h.inputs ("limit",Val.nat .size limit) (by simp [templateSourceValues])
theorem template_read_scratch (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor) :
    ctx.read "scratch" = .ok (Val.nat .size scratch) := h.inputs ("scratch",Val.nat .size scratch) (by simp [templateSourceValues])
theorem template_read_frames (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor) :
    ctx.read "frames" = .ok (Val.nat .size frames) := h.inputs ("frames",Val.nat .size frames) (by simp [templateSourceValues])
theorem template_read_cursor (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor) :
    ctx.read "i" = .ok (Val.nat .size cursor) := h.inputs ("i",Val.nat .size cursor) (by simp [templateSourceValues])

variable {a : EntryInput} {ctx : Surface.Context} {start limit scratch frames cursor : Nat}

structure TemplateBindings (a : EntryInput) (ctx : Surface.Context) (start limit scratch frames cursor : Nat) : Prop where
  start : ctx.read "start" = .ok (Val.nat .size start)
  limit : ctx.read "limit" = .ok (Val.nat .size limit)
  scratch : ctx.read "scratch" = .ok (Val.nat .size scratch)
  frames : ctx.read "frames" = .ok (Val.nat .size frames)
  cursor : ctx.read "i" = .ok (Val.nat .size cursor)
  source : ctx.buffer "b" = .ok (sourceBuffer a)
  tokens : ctx.buffer "toks" = .ok (tokenBuffer a)
  unreserved : ReservationsSafe ctx

theorem TemplateBindings.of_header (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor) :
    TemplateBindings a ctx start limit scratch frames cursor :=
  ⟨template_read_start h,template_read_limit h,template_read_scratch h,template_read_frames h,
    template_read_cursor h,h.source,h.tokens,h.unreserved⟩

theorem TemplateBindings.inputs (h : TemplateBindings a ctx start limit scratch frames cursor) :
    SourceInputs ctx (templateSourceValues start limit scratch frames cursor) := by
  intro pair member
  simp only [templateSourceValues,List.mem_cons,List.mem_nil_iff,or_false] at member
  rcases member with rfl|rfl|rfl|rfl|rfl
  · exact h.start
  · exact h.limit
  · exact h.scratch
  · exact h.frames
  · exact h.cursor

theorem TemplateBindings.set_cursor (h : TemplateBindings a ctx start limit scratch frames cursor) (next : Nat) :
    TemplateBindings a (ctx.set "i" (Val.nat .size next)) start limit scratch frames next := by
  constructor
  · exact (read_set_other _ _ _ _ (by decide)).trans h.start
  · exact (read_set_other _ _ _ _ (by decide)).trans h.limit
  · exact (read_set_other _ _ _ _ (by decide)).trans h.scratch
  · exact (read_set_other _ _ _ _ (by decide)).trans h.frames
  · exact read_set_scalar _ _ _ _
  · simpa only [Surface.Context.buffer,read_set_other _ _ _ _ (by decide : "b" ≠ "i")] using h.source
  · simpa only [Surface.Context.buffer,read_set_other _ _ _ _ (by decide : "toks" ≠ "i")] using h.tokens
  · exact h.unreserved

theorem TemplateBindings.set_frames (h : TemplateBindings a ctx start limit scratch frames cursor) (next : Nat) :
    TemplateBindings a (ctx.set "frames" (Val.nat .size next)) start limit scratch next cursor := by
  constructor
  · exact (read_set_other _ _ _ _ (by decide)).trans h.start
  · exact (read_set_other _ _ _ _ (by decide)).trans h.limit
  · exact (read_set_other _ _ _ _ (by decide)).trans h.scratch
  · exact read_set_scalar _ _ _ _
  · exact (read_set_other _ _ _ _ (by decide)).trans h.cursor
  · simpa only [Surface.Context.buffer,read_set_other _ _ _ _ (by decide : "b" ≠ "frames")] using h.source
  · simpa only [Surface.Context.buffer,read_set_other _ _ _ _ (by decide : "toks" ≠ "frames")] using h.tokens
  · exact h.unreserved

theorem TemplateBindings.set_aux (h : TemplateBindings a ctx start limit scratch frames cursor)
    (name : String) (value : Val)
    (fresh : name ∉ ["start","limit","scratch","frames","i","b","toks"]) :
    TemplateBindings a (ctx.set name value) start limit scratch frames cursor := by
  have hd (n : String) (mem : n ∈ ["start","limit","scratch","frames","i","b","toks"]) : n ≠ name :=
    fun eq => fresh (eq ▸ mem)
  constructor
  · exact (read_set_other _ _ _ _ (hd "start" (by simp))).trans h.start
  · exact (read_set_other _ _ _ _ (hd "limit" (by simp))).trans h.limit
  · exact (read_set_other _ _ _ _ (hd "scratch" (by simp))).trans h.scratch
  · exact (read_set_other _ _ _ _ (hd "frames" (by simp))).trans h.frames
  · exact (read_set_other _ _ _ _ (hd "i" (by simp))).trans h.cursor
  · simpa only [Surface.Context.buffer,read_set_other _ _ _ _ (hd "b" (by simp))] using h.source
  · simpa only [Surface.Context.buffer,read_set_other _ _ _ _ (hd "toks" (by simp))] using h.tokens
  · exact h.unreserved

theorem TemplateBindings.heap (h : TemplateBindings a ctx start limit scratch frames cursor) (heap : State) :
    TemplateBindings a {ctx with heap := heap} start limit scratch frames cursor :=
  ⟨h.start,h.limit,h.scratch,h.frames,h.cursor,h.source,h.tokens,h.unreserved⟩

theorem TemplateBindings.header (h : TemplateBindings a ctx start limit scratch frames cursor)
    (mem : ctx.heap.mem = ir.state.mem) (init : ctx.heap.initialized = ir.state.initialized) :
    TemplateSourceHeader a ir ctx start limit scratch frames cursor :=
  ⟨h.inputs,h.source,h.tokens,h.unreserved,mem,init⟩

end S6.Pilot.ScopeTemplate
