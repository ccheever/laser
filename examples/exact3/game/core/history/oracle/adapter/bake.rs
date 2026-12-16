            // Game::look_bake has already compared the listing with
            // the registered game description. Keep the static rows
            // and any original error alive until the scope decision.
            let (listing, refusal) = match (calls.look_bake)() {
                Ok(listing) => (listing, None),
                Err(fragment) => (None, Some(fragment)),
            };
            let mut rows = Vec::new();
            let mut bytes = Vec::new();
            let mut description = 0;
            if let Some(bake) = listing {
                description = bake.description;
                for (i, &(ty, key, data)) in bake.rows.iter().enumerate() {
                    rows.extend([ty, key, bytes.len() as u64, 0, data.len() as u64, i as u64]);
                    bytes.extend_from_slice(data);
                }
            }
            // One callback binding in this synchronous loan.
            let scope = k::gc_history_scope(1, 1, description, description, listing.is_some(),
                false, u32::from(refusal.is_some()), &rows, &bytes).unwrap();
            scopes.bake = match (scope.code, scope.provider) {
                (0, 0) => None,
                (0, 1) => listing,
                (1, _) => return Err(SimError::InitialContent(refusal.unwrap())),
                // A custom callback can return unchecked static data.
                // Keep its opaque listing on the original reader.
                (8, _) => listing,
                _ => unreachable!(),
            };
