use mod_api::{self, ClientHost, Hooks};

#[derive(Default)]
struct ZoomMod {
    is_zoomed: bool,
}

#[mod_api::horizon_mod]
impl Hooks for ZoomMod {
    /// Client tick: listens for player input and adjusts camera FOV
    fn client_tick(&mut self, host: &mut dyn ClientHost) {
        // Reads key status without invoking restricted OS or clipboard APIs
        if host.is_key_down("key.keyboard.v") || host.is_key_down("key.keyboard.z") {
            if !self.is_zoomed {
                self.is_zoomed = true;
                // Applies the zoom magnification factor
                host.set_fov_multiplier(0.25);
            }
        } else if self.is_zoomed {
            self.is_zoomed = false;
            // Restores normal field of view
            host.set_fov_multiplier(1.0);
        }
    }
}
