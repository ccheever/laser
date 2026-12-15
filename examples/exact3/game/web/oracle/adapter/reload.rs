//! Development-only Wasm reload bridge (`LLP 1183.009` O8–O12, O14; `LLP 1229` D4 Slice 3).
//!
//! Compiled out of release `wasm32` builds (`0 B` in shipping web deliveries, `P9`) and listed
//! in `CHECK_ONLY.exports` in `game/web/build.mjs`.

use crate::{Session, WebGame};
use exact_game_core::{ForkBudget, Player};
use exact_game_session::{split_with_content, Origin};

use crate::k;
type OriginFactory =
    fn(exact_game_core::Identity, Vec<u8>, u64, fn(&mut crate::Renderer)) -> Origin;

impl Session {
    fn diagnostic(&mut self, code: u32) -> u32 {
        let mut bytes = [0; 64];
        let n = k::gw_diagnostic(code, &mut bytes).unwrap();
        self.message = std::str::from_utf8(&bytes[..n as usize]).unwrap().into();
        self.code = "E0198";
        1
    }
    fn adopt_staged_inner<G: WebGame>(
        &mut self,
        allow_restart: u32,
        make_origin: OriginFactory,
    ) -> u32 {
        self.reset_queue(2, false);
        let mut parts = [0; 3];
        let status =
            k::gw_adopt(&self.bytes, cfg!(target_pointer_width = "32"), &mut parts).unwrap();
        if status != 0 {
            return self.diagnostic(status);
        }
        let args = self.bytes[4..parts[0] as usize].to_vec();
        let seed = parts[1];
        let blob = &self.bytes[parts[2] as usize..];
        let (bare_save, content) = match split_with_content(blob) {
            Ok(parts) => parts,
            Err(err) => return self.code(Err(err)),
        };
        let capabilities = self.session.capabilities();
        let done = self
            .session
            .adopt_staged_with(
                || Ok(make_origin(G::identity(), args, seed, G::producers)),
                |generation, lifetime| G::renderer(capabilities, generation, lifetime),
                bare_save,
                content.as_ref(),
                allow_restart != 0,
            )
            .and_then(|outcome| {
                self.inspect = G::inspect;
                let tick = self.session.next_tick().map_or(0, |t| t.0);
                let hash = self.session.hash()?;
                let reason = outcome.refusal().unwrap_or("");
                self.output
                    .resize(160 + 6 * (outcome.as_str().len() + reason.len()), 0);
                let n = k::gw_adopted(
                    &mut self.output,
                    outcome.as_str().as_bytes(),
                    tick,
                    hash,
                    outcome.refusal().is_some(),
                    reason.as_bytes(),
                )
                .unwrap();
                self.output.truncate(n as usize);
                Ok(())
            });
        self.code(done)
    }

    /// Adopts a held save under `Policy::Staged` without running `setup` (`Origin::of`).
    pub fn adopt_staged<G: WebGame>(&mut self, allow_restart: u32) -> u32 {
        self.adopt_staged_inner::<G>(allow_restart, Origin::of::<G>)
    }

    /// Adopts a held save under `Policy::Staged` for a game supplying content (`Origin::supplied`).
    pub fn adopt_staged_supplied<G: WebGame>(&mut self, allow_restart: u32) -> u32 {
        self.adopt_staged_inner::<G>(allow_restart, Origin::supplied::<G>)
    }

    /// Runs a 1-tick CoW fork probe on the staged world and writes its JSON receipt to `output`.
    pub fn probe_fork(&mut self) -> u32 {
        let budget = ForkBudget {
            ticks: k::gw_budget(true).unwrap(),
            bytes: k::gw_budget(false).unwrap(),
        };
        let done = self.session.probe_fork(budget).map(|p| {
            self.output.resize(128, 0);
            let n = k::gw_probe(&mut self.output, p.paused, p.ticks_run, p.hash).unwrap();
            self.output.truncate(n as usize);
        });
        self.code(done)
    }

    /// Serializes the lazily retained probe fork save bytes (only when witness hashes differ).
    pub fn forked_save(&mut self) -> u32 {
        let done = self
            .session
            .take_fork_save()
            .map(|bytes| self.output = bytes);
        self.code(done)
    }

    /// Ends staging (`Policy::Staged` -> `Policy::Live`) and delivers held outbox items once.
    pub fn commit_staged(&mut self) -> u32 {
        let done = self.session.commit_staged();
        self.code(done)
    }

    /// Flushes queued timestamped input and writes `[save][content_table][u32_len]` to `output`.
    pub fn save_with_content(&mut self) -> u32 {
        let done = self
            .flush_queued()
            .and_then(|()| self.session.save())
            .map(|save| self.output = self.session.with_content(&save));
        self.code(done)
    }

    /// Reconciles held actions (`player\taction` lines in `bytes`) on the staged world.
    pub fn reconcile_actions(&mut self) -> u32 {
        let mut triples = vec![0; self.bytes.len() + 3];
        let n = k::gw_actions(&self.bytes, &mut triples).unwrap();
        if n == u32::MAX {
            return self.diagnostic(4);
        }
        let kept: Vec<_> = triples[..n as usize]
            .chunks_exact(3)
            .map(|t| {
                (
                    Player(t[0] as u8),
                    std::str::from_utf8(&self.bytes[t[1] as usize..t[2] as usize])
                        .unwrap()
                        .to_owned(),
                )
            })
            .collect();
        let done = self.session.reconcile_actions(&kept);
        self.code(done)
    }

    /// Writes currently held `(player, action)` pairs as `player\taction\n` lines into `output`.
    pub fn holding_actions(&mut self) -> u32 {
        let done = self.session.holding_actions().map(|held| {
            self.output.clear();
            for (player, action) in held {
                let pos = self.output.len();
                self.output.resize(pos + action.len() + 5, 0);
                let end = k::gw_holding(&mut self.output, pos as u32, player.0, action.as_bytes())
                    .unwrap();
                self.output.truncate(end as usize);
            }
        });
        self.code(done)
    }
}
