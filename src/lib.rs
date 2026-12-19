mod freecam;

use std::sync::Mutex;

use mod_api::{
    self, CalculatePlayerTurnEvent, CameraPoseEvent, CameraType, ClientHost,
    ClientTickPostEvent, ComputeFovEvent, Flow, Hooks, InputKeyEvent, KeyAction,
    KeyConflictContext, KeyRegistration, MouseScrollingEvent, MovementInputEvent, PlayerTurnEvent,
    Registrar, RegistrationContext, SettingSpec, ZoomEvent,
};

const ID: &str = "my_zoom";
const ZOOM_KEY: &str = "zoom";
const DEFAULT_ZOOM_KEY: &str = "key.keyboard.z";
const FREECAM_KEY: &str = "freecam";
const DEFAULT_FREECAM_KEY: &str = "key.keyboard.f4";

const LEVEL_MIN: f64 = 2.0;
const LEVEL_MAX: f64 = 10.0;
const LEVEL_DEFAULT: f64 = 4.0;
const MIN_ZOOM: f32 = 1.25;
const MAX_ZOOM: f32 = 100.0;
const ENGINE_ZOOM_CAP: f32 = 10.0;
const ZOOM_STEP: f32 = 1.25;

const MOVES: [&str; 7] = [
    "key.keyboard.w",
    "key.keyboard.s",
    "key.keyboard.a",
    "key.keyboard.d",
    "key.keyboard.space",
    "key.keyboard.left.shift",
    "key.keyboard.left.control",
];

const VIEWS: [CameraType; 3] = [
    CameraType::FirstPerson,
    CameraType::ThirdPersonBack,
    CameraType::ThirdPersonFront,
];

#[derive(Clone, Copy, Debug, PartialEq)]
struct ZoomSettings {
    level: f32,
    smooth: bool,
    sensitivity: bool,
}

struct ZoomState {
    held: Option<(f32, ZoomSettings)>,
    extra_prev: f32,
    extra_curr: f32,
    last_smooth: bool,
}

impl Default for ZoomState {
    fn default() -> Self {
        Self {
            held: None,
            extra_prev: 1.0,
            extra_curr: 1.0,
            last_smooth: true,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct ZoomKey {
    down: bool,
    start: Option<ZoomSettings>,
}

impl ZoomState {
    fn idle(&self) -> bool {
        self.held.is_none()
    }

    fn key(&mut self, key: ZoomKey) {
        if !key.down {
            self.held = None;
        } else if self.held.is_none()
            && let Some(settings) = key.start
        {
            self.last_smooth = settings.smooth;
            self.held = Some((settings.level.clamp(MIN_ZOOM, MAX_ZOOM), settings));
        }
    }

    fn wheel(&mut self, steps: f32) -> bool {
        let Some((zoom, settings)) = &mut self.held else {
            return false;
        };
        *zoom = (*zoom * ZOOM_STEP.powf(steps)).clamp(MIN_ZOOM, MAX_ZOOM);
        if !settings.smooth {
            let target = (*zoom / ENGINE_ZOOM_CAP).max(1.0);
            self.extra_curr = target;
            self.extra_prev = target;
        }
        true
    }

    fn scroll(&mut self, key: ZoomKey, steps: f32) -> bool {
        self.key(key);
        self.wheel(steps)
    }

    fn tick_smooth(&mut self) {
        let target = match self.held {
            Some((factor, settings)) => {
                self.last_smooth = settings.smooth;
                (factor / ENGINE_ZOOM_CAP).max(1.0)
            }
            None => 1.0,
        };
        self.extra_prev = self.extra_curr;
        if !self.last_smooth {
            self.extra_curr = target;
        } else {
            self.extra_curr += (target - self.extra_curr) * 0.55;
            if (target - self.extra_curr).abs() < 0.001 {
                self.extra_curr = target;
            }
        }
    }

    fn extra_fov_scale(&self, partial: f32) -> f32 {
        self.extra_prev + (self.extra_curr - self.extra_prev) * partial
    }

    fn extra_turn_scale(&self) -> Option<f64> {
        let (factor, settings) = self.held?;
        if settings.sensitivity && factor > ENGINE_ZOOM_CAP {
            Some(f64::from(ENGINE_ZOOM_CAP / factor))
        } else {
            None
        }
    }

    fn view(&self) -> Option<mod_api::Zoom> {
        let (factor, settings) = self.held?;
        let capped = factor.min(ENGINE_ZOOM_CAP);
        Some(mod_api::Zoom {
            factor: capped,
            smooth: settings.smooth,
            turn: if settings.sensitivity { 1.0 / capped } else { 1.0 },
        })
    }
}

#[derive(Default)]
struct ZoomFreecam {
    zoom: Mutex<ZoomState>,
}

impl ZoomFreecam {
    fn zoom_state(&self) -> std::sync::MutexGuard<'_, ZoomState> {
        self.zoom.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn read_zoom_key(&self, host: &dyn ClientHost) -> ZoomKey {
        let down = host.is_down(ID, ZOOM_KEY);
        let idle = self.zoom_state().idle();
        let start = (down && idle && host.playing() && host.on(ID)).then(|| ZoomSettings {
            level: host.setting_f64("level").unwrap_or(LEVEL_DEFAULT) as f32,
            smooth: host.setting_bool("smooth").unwrap_or(true),
            sensitivity: host.setting_bool("sensitivity").unwrap_or(true),
        });
        ZoomKey { down, start }
    }

    fn follow_zoom_key(&self, host: &dyn ClientHost) {
        let key = self.read_zoom_key(host);
        self.zoom_state().key(key);
    }
}

fn freecam_settings(host: &dyn ClientHost) -> freecam::Settings {
    freecam::Settings::new(
        host.setting_bool("noclip").unwrap_or(true),
        host.setting_f64("speed").unwrap_or(freecam::DEFAULT_SPEED),
    )
}

fn enter_freecam(host: &mut dyn ClientHost) {
    let Some(camera) = host.camera() else { return };
    let view = VIEWS
        .iter()
        .position(|v| *v == host.camera_type())
        .unwrap_or(0) as u8;
    freecam::set_settings(freecam_settings(host));
    freecam::start(camera.position, camera.yaw, camera.pitch, view);
    host.set_camera_type(CameraType::ThirdPersonBack);
}

fn exit_freecam(host: &mut dyn ClientHost) {
    if let Some(view) = freecam::stop() {
        host.set_camera_type(VIEWS[usize::from(view).min(VIEWS.len() - 1)]);
    }
}

#[mod_api::horizon_mod]
impl Hooks for ZoomFreecam {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.register_key_mapping(
            KeyRegistration::new(ZOOM_KEY, DEFAULT_ZOOM_KEY)
                .label("Zoom")
                .context(KeyConflictContext::InGame),
        );
        r.register_key_mapping(
            KeyRegistration::new(FREECAM_KEY, DEFAULT_FREECAM_KEY)
                .label("Freecam")
                .context(KeyConflictContext::InGame),
        );

        let specs = [
            SettingSpec::range("level", "Starting Zoom", LEVEL_MIN, LEVEL_MAX, 1.0, LEVEL_DEFAULT),
            SettingSpec::toggle("smooth", "Smooth Zoom", true),
            SettingSpec::toggle("sensitivity", "Slower Turning", true),
            SettingSpec::toggle("noclip", "Freecam Noclip", true),
            SettingSpec::range(
                "speed",
                "Freecam Speed",
                freecam::MIN_SPEED,
                freecam::MAX_SPEED,
                freecam::SPEED_STEP,
                freecam::DEFAULT_SPEED,
            ),
        ];
        for spec in specs {
            let _ = r.register_setting(spec);
        }
    }

    fn input_key(&self, host: &mut dyn ClientHost, event: &mut InputKeyEvent<'_>) {
        let pressed = match event.action {
            KeyAction::Press => true,
            KeyAction::Release => false,
            _ => return,
        };
        if freecam::active()
            && let Some(input) = MOVES.iter().position(|m| *m == event.key)
            && (!pressed || host.playing())
        {
            freecam::hold(input, pressed);
        }
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        {
            let key = self.read_zoom_key(host);
            let mut state = self.zoom_state();
            state.key(key);
            state.tick_smooth();
        }

        while host.consume_click(ID, FREECAM_KEY) {
            if freecam::active() {
                exit_freecam(host);
            } else {
                enter_freecam(host);
            }
        }
        if !freecam::active() {
            return;
        }
        if host.camera_entity().is_none() {
            exit_freecam(host);
            return;
        }
        host.set_camera_type(CameraType::ThirdPersonBack);
        let current = freecam_settings(host);
        freecam::set_settings(current);
        let host = &*host;
        freecam::tick(|block| !current.noclip && !host.block_collision(block).is_empty());
    }

    fn movement_input(&self, _: &dyn ClientHost, event: &mut MovementInputEvent) {
        if freecam::active() {
            event.forward = 0.0;
            event.strafe = 0.0;
            event.jump = false;
            event.sneak = false;
            event.forward_key = false;
            event.backward_key = false;
            event.left_key = false;
            event.right_key = false;
            event.sprint = false;
        }
    }

    fn calculate_player_turn(&self, _: &dyn ClientHost, event: &mut CalculatePlayerTurnEvent) {
        if let Some(scale) = self.zoom_state().extra_turn_scale() {
            event.mouse_sensitivity *= scale;
        }
    }

    fn player_turn(&self, _: &dyn ClientHost, event: &mut PlayerTurnEvent) -> Flow {
        if freecam::turn(event.xo, event.yo) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn camera_pose(&self, _: &dyn ClientHost, event: &mut CameraPoseEvent<'_>) {
        if freecam::active()
            && let Some((at, yaw, pitch)) = freecam::view(event.partial)
        {
            *event.position = at;
            event.yaw = yaw;
            event.pitch = pitch;
        }
    }

    fn zoom(&self, host: &dyn ClientHost, _: &mut ZoomEvent) -> Option<mod_api::Zoom> {
        self.follow_zoom_key(host);
        self.zoom_state().view()
    }

    fn compute_fov(&self, _: &dyn ClientHost, event: &mut ComputeFovEvent) {
        let extra = self.zoom_state().extra_fov_scale(event.partial);
        if extra > 1.001 {
            event.degrees = (event.degrees / extra).clamp(1.0, 179.0);
        }
    }

    fn mouse_scrolling(&self, host: &mut dyn ClientHost, event: &mut MouseScrollingEvent) -> Flow {
        let key = self.read_zoom_key(host);
        if self.zoom_state().scroll(key, event.scroll[1] as f32) {
            return Flow::Cancel;
        }
        if freecam::active()
            && let Some(changed) = freecam::wheel(event.scroll[1] as f32)
        {
            host.set_setting(ID, "speed", &changed.speed.to_string());
            return Flow::Cancel;
        }
        Flow::Continue
    }
}
