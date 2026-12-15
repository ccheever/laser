use crate::{AccountDoor, Directories, DoorConfig, Opener, SharedStore};
use exact_engine_api::{Platform, Viewport};
use exact_engine_origin::{Collecting, Origin};
use exact_origin_state::Draws;
use exact_secrets::LeasedBackend;
use exact_store_api::StoreDirectory;
use std::{rc::Rc, sync::Arc};

/// What an account product's build selects for its engine.
#[derive(Clone)]
pub struct Product {
    /// The session number every engine opens on.
    pub session: u64,
    pub viewport: Viewport,
    /// The host's text measure, made for each engine.
    pub platform: Rc<dyn Fn() -> Box<dyn Platform>>,
    /// A fresh row key for each add.
    pub draw: Rc<dyn Fn() -> [u8; 16]>,
    /// Opt-in virtualized list row-pair matcher callback (`LLP 1251.000`).
    #[cfg(not(target_os = "android"))]
    pub row_pairs: Option<exact_engine_origin::RowPairConfig>,
}

impl Product {
    pub fn opener(self) -> Opener {
        Rc::new(move |selection, launched| {
            let mut job = [0; 3];
            let mut id = Some(launched.app_id);
            let mut selection = Some(selection);
            let (mut origin, mut platform, mut result) = (None, None, None);
            loop {
                let next = ad_bindings::ad_opener(
                    &mut job,
                    self.session,
                    launched.epoch,
                    matches!(result, Some(Ok(_))),
                    cfg!(not(target_os = "android")),
                )
                .unwrap();
                match next {
                    5 => {
                        let draw = self.draw.clone();
                        origin = Some(Origin {
                            app_id: id.take().unwrap(),
                            epoch: job[2],
                            draws: Draws::Live(Box::new(move || draw())),
                        });
                    }
                    1 => platform = Some((self.platform)()),
                    2 => {
                        result = Some(Collecting::opened_with_accounts(
                            selection.take().unwrap(),
                            job[1],
                            platform.take().unwrap(),
                            self.viewport,
                            origin.take().unwrap(),
                        ));
                    }
                    #[cfg(not(target_os = "android"))]
                    3 => result
                        .as_mut()
                        .unwrap()
                        .as_mut()
                        .unwrap()
                        .set_row_pairs(self.row_pairs),
                    0 | 4 => return result.unwrap(),
                    _ => unreachable!("invalid opener continuation"),
                }
            }
        })
    }
}

impl<'a, B: LeasedBackend + 'static> AccountDoor<'a, B> {
    pub fn launch(
        config: DoorConfig,
        product: Product,
        backend: &'a SharedStore<B>,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<Self, String> {
        Self::open(config, backend, product.opener(), wake)
    }
}

impl<'a, B: LeasedBackend + 'static, D: StoreDirectory + 'static> AccountDoor<'a, B, D> {
    pub fn launch_in(
        config: DoorConfig,
        product: Product,
        backend: &'a SharedStore<B>,
        directories: Directories<D>,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<Self, String> {
        Self::open_in(config, backend, directories, product.opener(), wake)
    }
}
