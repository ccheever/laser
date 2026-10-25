import Validator.Showcase.LexerCore.RootPhysical.Syntax
import Validator.Showcase.LexerCore.RootPhysical.Metadata
import Validator.Showcase.LexerCore.SourceFacts
import Validator.Showcase.LexerCore.Rules.LocalRestrict
import Validator.Showcase.LexerCore.Rules.EnvFacts
import Validator.Showcase.LexerCore.Rules.LoopSteps

/-!
[inferred] The physical-line stage changes only root locals and allocates
helper cells. Its source, output prefixes and indentation charge stay fixed.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve the complete caller resources.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootPhysical
open RootSplit Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

abbrev rootParams : List Name := ["n@4773","tok_cap@4807"]
def keep : List Name := LexState.names "s@5117" ++
  ["count@5214","n@4773","tok_cap@4807","consumed@5293","next@5638","end@5725"]
def env (a : EntryInput) (s : LexState) (count : Nat) : Env :=
  s.values "s@5117" ++ [("count@5214",u64 count),("n@4773",u64 a.n),
    ("tok_cap@4807",u64 a.tokenCapacity),("consumed@5293",u64 a.n)]

theorem params_shape : LaserFragment.fn_935.params.flatMap paramNames = rootParams := rfl

theorem root_source (h : RootBuffers a c) : Source a c := by
  refine ⟨h.1,?_⟩
  unfold Frame.buffer
  rw [h.2]
  rfl

theorem root_buffers_same (h : RootBuffers a c) (frame : t.frame = c.frame)
    (mem : t.state.mem = c.state.mem) (init : t.state.initialized = c.state.initialized) :
    RootBuffers a t :=
  ⟨context_of_same_bytes h.1 frame mem init,by simpa only [frame] using h.2⟩

theorem indent_same (h : IndentStack a c base count paid)
    (mem : t.state.mem = c.state.mem) (init : t.state.initialized = c.state.initialized) :
    IndentStack a t base count paid := by
  have levels : levelIndent t base = levelIndent c base := by
    funext i; simp only [levelIndent,mem]
  simpa only [IndentStack,LevelPrefix,Initialized,levels,mem,init] using h

theorem refusal_same (h : RefusalPrefix a c count)
    (mem : t.state.mem = c.state.mem) (init : t.state.initialized = c.state.initialized) :
    RefusalPrefix a t count := by
  simpa only [RefusalPrefix,Initialized,mem,init] using h

theorem restrict_read_effect (h : ReadEffect larger f s t)
    (sub : ∀ n ∈ smaller, n ∈ larger) : ReadEffect smaller f s t :=
  ⟨h.1.restrict sub,h.2⟩

theorem restrict_read_path (h : ReadPath lexerS3 a larger c t)
    (sub : ∀ n ∈ smaller, n ∈ larger) : ReadPath lexerS3 a smaller c t := by
  obtain ⟨n,hp,hs,hm,hf,hc,he⟩ := h
  exact ⟨n,hp,hs,hm,hf,hc,restrict_read_effect he sub⟩

theorem path_of_read (live : LiveFrame LaserFragment.fn_935 c)
    (h : ReadPath lexerS3 a keep c t) : RootSplit.Path a c t := by
  apply Split.Path.of_read live
  rw [params_shape]
  exact restrict_read_path h (by
    intro n hn
    simp only [List.mem_cons,List.not_mem_nil,or_false] at hn
    rcases hn with rfl | rfl <;> simp [keep])

theorem inputs_read (h : Inputs c xs) (frame : t.frame = c.frame)
    (effect : ReadEffect keep c.frame c.state t.state)
    (preserves : ∀ nv ∈ xs, nv.1 ∈ keep) : Inputs t xs := by
  intro nv member
  rw [frame]
  change c.frame.read {t.state with accesses := c.state.accesses} nv.1 = .ok nv.2
  rw [effect.1.2.2.2.2.2 nv.1 (preserves nv member)]
  exact h nv member

theorem current_read (h : Current a c s count) (frame : t.frame = c.frame)
    (callers : t.callers = c.callers) (effect : ReadEffect keep c.frame c.state t.state) :
    Current a t s count := by
  rcases h with ⟨buf,live,scope,bounded,reads,tokens,refusals⟩
  have localLive := live.local (t := {t with state := {t.state with accesses := c.state.accesses}})
    frame callers effect.1
  refine ⟨root_buffers_same buf frame effect.1.2.1 effect.1.2.2.1,?_,callers.trans scope,bounded,
    inputs_read reads frame effect ?_,tokenPrefix_of_same_bytes tokens effect.1.2.1 effect.1.2.2.1,
    refusal_same refusals effect.1.2.1 effect.1.2.2.1⟩
  · exact live.after frame callers (Nat.le_of_eq effect.1.1.symm) localLive.fresh
  · simp [LexState.values,keep,LexState.names]

theorem invariant_read (h : RootInvariant a c s count) (frame : t.frame = c.frame)
    (effect : ReadEffect keep c.frame c.state t.state) : RootInvariant a t s count := by
  rcases h with ⟨buf,bounded,nref,line,depth,refs,reads,tokens,refusals,stack,budget⟩
  exact ⟨root_buffers_same buf frame effect.1.2.1 effect.1.2.2.1,bounded,nref,line,depth,refs,
    inputs_read reads frame effect (by simp [LexState.values,keep,LexState.names]),
    tokenPrefix_of_same_bytes tokens effect.1.2.1 effect.1.2.2.1,
    refusal_same refusals effect.1.2.1 effect.1.2.2.1,
    indent_same stack effect.1.2.1 effect.1.2.2.1,budget⟩

theorem header_current (inv : HeaderInv a h) : Current a h.c h.s h.count := by
  rcases inv with ⟨⟨buf,bounded,nref,line,depth,refs,reads,tokens,refusals,stack,budget⟩,
    reserve,live,callers,constants,todo,decrease⟩
  refine ⟨buf,live,callers,bounded,?_,tokens,refusals⟩
  intro nv member
  simp only [List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with state | rfl | rfl | rfl
  · exact reads nv (List.mem_append_left _ state)
  · exact reads _ (by simp)
  · exact constants _ (by simp)
  · exact constants _ (by simp)

theorem env_inputs (cur : Current a c s count)
    (consumed : Inputs c [("consumed@5293",u64 a.n)]) : Inputs c (env a s count) := by
  intro nv member
  simp only [env,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with state | rfl | rfl | rfl | rfl
  · exact cur.2.2.2.2.1 nv (List.mem_append_left _ state)
  · exact cur.2.2.2.2.1 _ (by simp)
  · exact cur.2.2.2.2.1 _ (by simp)
  · exact cur.2.2.2.2.1 _ (by simp)
  · exact consumed _ (by simp)

end Validator.Showcase.FragmentV1.Lexer.RootPhysical
