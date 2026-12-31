//! Runs a rally stage from countdown to finish.

use godot::classes::notify::Node3DNotification;
use godot::classes::viewport::Msaa;
use godot::classes::{
    AudioStreamPlayer, Button, Camera3D, Control, DisplayServer, INode3D, InputEvent, Label,
    Node3D, Os,
};
use godot::prelude::*;
use racer_core::car_model::BodyShape;
use racer_core::driver::Driver;
use racer_core::glam::Vec3;
use racer_core::rng::Rng;
use racer_core::scenery::Scenery;
use racer_core::track::{Season, Track};
use racer_core::vehicle::{Car, CarSpec, Controls, DT, Damage, Impact};
use racer_core::{lerp, smoothstep, sound};

use crate::car_view::CarView;
use crate::controls::{self, PlayerInput, TouchButton};
use crate::convert::{self, vector};
use crate::effects::MotionBlur;
use crate::hud::{Hud, HudState};
use crate::records::{self, Times, format_time};
use crate::settings::{Quality, Settings, season_name};
use crate::trail::Trails;
use crate::world::World;

const COUNTDOWN: f32 = 3.0;
const SPLITS: usize = 3;
const SPLIT_SHOWN_FOR: f32 = 4.0;
/// Jumping further ahead than this means cutting across the stage.
const LONGEST_CUT: f32 = 70.0;

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    /// Waits a couple of frames so the loading message gets drawn.
    Loading(u32),
    Countdown(f32),
    Racing,
    Finished,
}

#[derive(Clone, Copy, PartialEq)]
enum View {
    Chase,
    Far,
    Bonnet,
}

/// Everything belonging to the stage being driven.
struct Stage {
    track: Track,
    scenery: Scenery,
    world: World,
    car: Car,
    last_car: Car,
    view: CarView,
    trails: Trails,
    time: f32,
    /// How long the engine has been broken.
    dead_for: f32,
    progress: f32,
    splits: Times,
    best: Times,
    split_shown: Option<(f32, f32)>,
    /// How long the car has been off the course or on its roof.
    stuck_for: f32,
}

/// Command line switches for testing, after `--`.
#[derive(Default)]
struct Switches {
    demo: bool,
    /// Drive straight on, into whatever is there.
    crash: bool,
    touch: bool,
    /// Circle the car with the camera, to look at its model.
    orbit: bool,
    look: f32,
    season: Option<Season>,
    quality: Option<Quality>,
    seed: Option<u32>,
    start_at: Option<f32>,
}

impl Switches {
    fn read() -> Self {
        let mut switches = Self::default();
        for argument in Os::singleton().get_cmdline_user_args().as_slice() {
            let argument = argument.to_string();
            let (name, value) = argument.split_once('=').unwrap_or((&argument, ""));
            match name {
                "--demo" => switches.demo = true,
                "--crash" => switches.crash = true,
                "--look" => {
                    switches.look = value.parse::<f32>().unwrap_or(0.0).to_radians();
                }
                "--orbit" => switches.orbit = true,
                "--touch" => switches.touch = true,
                "--summer" => switches.season = Some(Season::Summer),
                "--winter" => switches.season = Some(Season::Winter),
                "--low" => switches.quality = Some(Quality::Low),
                "--medium" => switches.quality = Some(Quality::Medium),
                "--high" => switches.quality = Some(Quality::High),
                "--seed" => switches.seed = value.parse().ok(),
                "--at" => switches.start_at = value.parse().ok(),
                _ => godot_warn!("Unknown switch {argument}"),
            }
        }
        switches
    }
}

#[derive(GodotClass)]
#[class(base=Node3D)]
pub struct Race {
    #[export]
    camera: OnEditor<Gd<Camera3D>>,
    #[export]
    hud: OnEditor<Gd<Hud>>,
    #[export]
    loading: OnEditor<Gd<Control>>,
    #[export]
    menu: OnEditor<Gd<Control>>,
    #[export]
    menu_title: OnEditor<Gd<Label>>,
    #[export]
    menu_details: OnEditor<Gd<Label>>,
    #[export]
    resume_button: OnEditor<Gd<Button>>,
    #[export]
    restart_button: OnEditor<Gd<Button>>,
    #[export]
    new_stage_button: OnEditor<Gd<Button>>,
    #[export]
    season_button: OnEditor<Gd<Button>>,
    #[export]
    quality_button: OnEditor<Gd<Button>>,
    #[export]
    blur_button: OnEditor<Gd<Button>>,
    #[export]
    beeper: OnEditor<Gd<AudioStreamPlayer>>,

    phase: Phase,
    paused: bool,
    seed: u32,
    stage: Option<Stage>,
    input: PlayerInput,
    switches: Switches,
    settings: Settings,
    blur: Option<MotionBlur>,
    /// Smoothed frames per second.
    fps: f32,
    view: View,
    unspent: f32,
    camera_heading: Vec3,
    camera_shake: f32,
    base: Base<Node3D>,
}

#[godot_api]
impl INode3D for Race {
    fn init(base: Base<Node3D>) -> Self {
        Self {
            camera: OnEditor::default(),
            hud: OnEditor::default(),
            loading: OnEditor::default(),
            menu: OnEditor::default(),
            menu_title: OnEditor::default(),
            menu_details: OnEditor::default(),
            resume_button: OnEditor::default(),
            restart_button: OnEditor::default(),
            new_stage_button: OnEditor::default(),
            season_button: OnEditor::default(),
            quality_button: OnEditor::default(),
            blur_button: OnEditor::default(),
            beeper: OnEditor::default(),
            phase: Phase::Loading(3),
            paused: false,
            seed: 1,
            stage: None,
            input: PlayerInput::new(),
            switches: Switches::default(),
            settings: Settings::load(),
            blur: None,
            fps: 60.0,
            view: View::Chase,
            unspent: 0.0,
            camera_heading: Vec3::NEG_Z,
            camera_shake: 0.0,
            base,
        }
    }

    fn ready(&mut self) {
        controls::register_actions();
        self.switches = Switches::read();
        self.settings = Settings::load();
        self.settings.season = self.switches.season.unwrap_or(self.settings.season);
        self.settings.quality = self.switches.quality.unwrap_or(self.settings.quality);
        self.blur = Some(MotionBlur::new(&mut self.camera));
        self.seed = self.switches.seed.unwrap_or(1);
        self.input.touch |= self.switches.touch;
        self.menu.set_visible(false);

        let this = self.to_gd();
        self.resume_button
            .signals()
            .pressed()
            .connect_other(&this, |race: &mut Self| race.set_paused(false));
        self.restart_button
            .signals()
            .pressed()
            .connect_other(&this, |race: &mut Self| race.load(race.seed));
        self.new_stage_button
            .signals()
            .pressed()
            .connect_other(&this, |race: &mut Self| {
                let now = godot::classes::Time::singleton().get_ticks_usec();
                race.load(1 + Rng::new(now).below(9999) as u32);
            });
        self.season_button
            .signals()
            .pressed()
            .connect_other(&this, |race: &mut Self| {
                race.settings.season = match race.settings.season {
                    Season::Summer => Season::Winter,
                    Season::Winter => Season::Summer,
                };
                race.settings_changed();
                race.load(race.seed);
            });
        self.quality_button
            .signals()
            .pressed()
            .connect_other(&this, |race: &mut Self| {
                race.settings.quality = race.settings.quality.next();
                race.settings_changed();
                race.load(race.seed);
            });
        self.blur_button
            .signals()
            .pressed()
            .connect_other(&this, |race: &mut Self| {
                race.settings.motion_blur = !race.settings.motion_blur;
                race.settings_changed();
            });
        self.label_settings();
    }

    fn input(&mut self, event: Gd<InputEvent>) {
        let touched = self.input.handle(&event);
        if self.menu.is_visible() {
            if event.is_action_pressed(controls::PAUSE) && self.paused {
                self.set_paused(false);
            }
            return;
        }
        let pressed = |name: &str, button| event.is_action_pressed(name) || touched == Some(button);
        if pressed(controls::PAUSE, TouchButton::Pause) {
            self.set_paused(true);
        } else if pressed(controls::CAMERA, TouchButton::Camera) {
            self.view = match self.view {
                View::Chase => View::Far,
                View::Far => View::Bonnet,
                View::Bonnet => View::Chase,
            };
        } else if pressed(controls::RESET, TouchButton::Reset) && self.phase == Phase::Racing {
            self.put_back_on_road();
        }
    }

    fn on_notification(&mut self, what: Node3DNotification) {
        let leaving = [
            Node3DNotification::WM_GO_BACK_REQUEST,
            Node3DNotification::APPLICATION_PAUSED,
        ];
        if leaving.contains(&what) && matches!(self.phase, Phase::Racing | Phase::Countdown(_)) {
            self.set_paused(true);
        }
    }

    fn process(&mut self, delta: f64) {
        let delta = (delta as f32).min(0.1);
        match self.phase {
            Phase::Loading(0) => self.start_stage(),
            Phase::Loading(frames) => {
                self.phase = Phase::Loading(frames - 1);
                return;
            }
            _ => {}
        }
        if self.paused {
            return;
        }
        let controls = self.choose_controls();
        self.count_down(delta);

        self.unspent += delta;
        while self.unspent >= DT {
            self.unspent -= DT;
            self.step(&controls);
        }
        self.show_frame(&controls, delta);
    }
}

impl Race {
    fn load(&mut self, seed: u32) {
        self.seed = seed;
        self.menu.set_visible(false);
        self.loading.set_visible(true);
        self.hud.set_visible(false);
        self.paused = false;
        if let Some(mut stage) = self.stage.take() {
            stage.world.root.queue_free();
            stage.view.root.queue_free();
            stage.trails.root.queue_free();
            stage.view.debris().clone().queue_free();
        }
        self.phase = Phase::Loading(3);
    }

    fn start_stage(&mut self) {
        let Settings {
            season, quality, ..
        } = self.settings;
        self.apply_quality();
        let track = Track::generate(self.seed, season);
        let scenery = Scenery::generate(&track);
        let world = World::build(&track, &scenery, quality);
        let start = self.switches.start_at.unwrap_or(track.start);
        let car = Car::on_road(CarSpec::rally_hatch(), &track, start);
        let view = CarView::build(&BodyShape::rally_hatch(), season, quality);
        let trails = Trails::new(season, quality);
        self.base_mut().add_child(&trails.root);
        if let Some(blur) = &mut self.blur {
            blur.cut();
        }
        self.base_mut().add_child(&world.root);
        self.base_mut().add_child(view.debris());
        self.base_mut().add_child(&view.root);

        self.camera_heading = car.forward();
        self.stage = Some(Stage {
            best: records::best(self.seed, season),
            progress: start,
            last_car: car.clone(),
            track,
            scenery,
            world,
            car,
            view,
            trails,
            time: 0.0,
            dead_for: 0.0,
            splits: Times::default(),
            split_shown: None,
            stuck_for: 0.0,
        });
        self.loading.set_visible(false);
        self.hud.set_visible(true);
        self.unspent = 0.0;
        self.phase = if self.switches.start_at.is_some() {
            Phase::Racing
        } else {
            Phase::Countdown(COUNTDOWN)
        };
    }

    fn choose_controls(&self) -> Controls {
        let Some(stage) = &self.stage else {
            return Controls::default();
        };
        let waiting = Controls {
            handbrake: true,
            ..Default::default()
        };
        match self.phase {
            Phase::Racing if self.switches.crash => Controls {
                throttle: 1.0,
                ..Default::default()
            },
            Phase::Racing if self.switches.demo => {
                Driver { skill: 0.56 }.drive(&stage.car, &stage.track)
            }
            Phase::Racing => self.input.read(),
            // Roll to a stop under control after the finish.
            Phase::Finished if stage.car.speed() > 2.0 => Controls {
                throttle: 0.0,
                brake: 0.5,
                ..Driver { skill: 0.5 }.drive(&stage.car, &stage.track)
            },
            _ => waiting,
        }
    }

    fn count_down(&mut self, delta: f32) {
        let Phase::Countdown(left) = self.phase else {
            return;
        };
        let now = left - delta;
        if now <= 0.0 {
            self.phase = Phase::Racing;
            self.beep(880.0, 0.5);
        } else {
            if now.ceil() < left.ceil() || left == COUNTDOWN {
                self.beep(440.0, 0.18);
            }
            self.phase = Phase::Countdown(now);
        }
    }

    fn beep(&mut self, pitch: f32, seconds: f32) {
        self.beeper
            .set_stream(&convert::sound(&sound::beep(pitch, seconds), false));
        self.beeper.play();
    }

    /// One physics step, plus the rules that depend on it.
    fn step(&mut self, controls: &Controls) {
        let racing = self.phase == Phase::Racing;
        let Some(stage) = &mut self.stage else {
            return;
        };
        let mut impacts: Vec<Impact> = Vec::new();
        stage.last_car = stage.car.clone();
        stage
            .car
            .step(controls, &stage.track, &stage.scenery, &mut impacts);

        for impact in &impacts {
            stage.view.take_hit(impact, &stage.car);
            self.camera_shake = self.camera_shake.max(impact.severity().sqrt() * 0.5);
            if let Some(index) = impact.sign {
                let sign = stage.world.signs[index].clone();
                let velocity = stage.car.vel * 0.8 + Vec3::Y * 4.0;
                stage.view.throw(sign.upcast(), Vec3::Y * 0.9, velocity);
            }
        }
        if !racing {
            return;
        }

        stage.time += DT;
        if stage.car.damage.engine_dead() {
            stage.dead_for += DT;
            if stage.dead_for > 2.5 {
                self.phase = Phase::Finished;
                self.open_menu("Engine failed", "Out of the stage", false);
                return;
            }
        }
        let car = &stage.car;
        let place = stage.track.locate(car.pos.x, car.pos.z);
        let on_course = place.is_some_and(|(_, side)| side.abs() < 18.0) && car.up().y > 0.25;
        // Playing on the ice is fine; driving into the water is not.
        let on_lake = stage
            .track
            .lake
            .is_some_and(|lake| lake.outside(car.pos.x, car.pos.z) < 0.0);
        let (sunk, on_ice) = match self.settings.season {
            Season::Summer => {
                let level = stage.track.lake.map_or(f32::MIN, |lake| lake.level);
                (on_lake && car.pos.y < level + 0.1, false)
            }
            Season::Winter => (false, on_lake && car.up().y > 0.25),
        };
        stage.stuck_for = if on_course || on_ice {
            0.0
        } else {
            stage.stuck_for + DT
        };
        let cut = place.is_some_and(|(s, _)| s > stage.progress + LONGEST_CUT);
        if let Some((s, _)) = place.filter(|_| on_course && !cut) {
            stage.progress = s;
        }
        if cut || sunk || stage.stuck_for > 2.5 {
            self.put_back_on_road();
            return;
        }

        let done = stage.splits.0.len();
        let gate = stage.track.start + stage.track.length() * (done + 1) as f32 / SPLITS as f32;
        if stage.progress >= gate {
            stage.splits.0.push(stage.time);
            if let Some(best) = stage.best.0.get(done) {
                stage.split_shown = Some((stage.time - best, stage.time + SPLIT_SHOWN_FOR));
            }
            if done + 1 == SPLITS {
                self.finish();
            }
        }
    }

    fn finish(&mut self) {
        self.phase = Phase::Finished;
        let Some(stage) = &self.stage else {
            return;
        };
        let (time, best) = (stage.time, stage.best.total());
        godot_print!("Stage {} finished in {}", self.seed, format_time(time));
        let details = match best {
            Some(best) if time >= best => {
                format!("Best {}   +{:.1} s", format_time(best), time - best)
            }
            Some(best) => format!("New best, by {:.1} s", best - time),
            None => "First time on this stage".into(),
        };
        if best.is_none_or(|best| time < best) && !self.switches.demo {
            records::save(self.seed, self.settings.season, &stage.splits);
        }
        self.open_menu(&format!("Finish {}", format_time(time)), &details, false);
    }

    fn put_back_on_road(&mut self) {
        if let Some(stage) = &mut self.stage {
            stage.car.place(&stage.track, stage.progress);
            stage.last_car = stage.car.clone();
            stage.stuck_for = 0.0;
            self.camera_heading = stage.car.forward();
        }
        if let Some(blur) = &mut self.blur {
            blur.cut();
        }
    }

    fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
        if paused {
            if let Some(stage) = &mut self.stage {
                stage.view.mute();
            }
            let title = format!("Stage {}", self.seed);
            let details = format!("Paused   {:.0} fps", self.fps);
            self.open_menu(&title, &details, true);
        } else {
            self.menu.set_visible(false);
        }
    }

    fn open_menu(&mut self, title: &str, details: &str, can_resume: bool) {
        self.input.let_go_of_all();
        self.menu_title.set_text(title);
        self.menu_details.set_text(details);
        self.resume_button.set_visible(can_resume);
        self.menu.set_visible(true);
        let first = if can_resume {
            &mut self.resume_button
        } else {
            &mut self.restart_button
        };
        first.grab_focus();
    }

    fn label_settings(&mut self) {
        let Settings {
            season,
            quality,
            motion_blur,
        } = self.settings;
        let blur = if motion_blur { "on" } else { "off" };
        self.season_button
            .set_text(&format!("Season: {}", season_name(season)));
        self.quality_button
            .set_text(&format!("Graphics: {}", quality.name()));
        self.blur_button.set_text(&format!("Motion blur: {blur}"));
    }

    fn settings_changed(&mut self) {
        self.settings.save();
        self.label_settings();
    }

    fn apply_quality(&mut self) {
        let quality = self.settings.quality;
        if let Some(mut screen) = self.base().get_viewport() {
            screen.set_scaling_3d_scale(quality.render_scale());
            screen.set_msaa_3d(if quality == Quality::Low {
                Msaa::DISABLED
            } else {
                Msaa::MSAA_2X
            });
        }
    }

    fn show_frame(&mut self, controls: &Controls, delta: f32) {
        let blend = self.unspent / DT;
        let Some(stage) = &mut self.stage else {
            return;
        };
        let braking = if stage.car.gear < 0 {
            controls.throttle > 0.1
        } else {
            controls.brake > 0.1 || controls.handbrake
        };
        stage.view.update(
            &stage.last_car,
            &stage.car,
            blend,
            &stage.track,
            controls.throttle,
            braking,
            delta,
        );
        stage.trails.update(&stage.car, &stage.track);
        self.move_camera(blend, delta);
        self.update_effects(delta);
        self.show_hud();
    }

    /// Everything that follows the camera, once it is in place.
    fn update_effects(&mut self, delta: f32) {
        self.fps += (1.0 / delta.max(1e-3) - self.fps) * (delta * 2.0).min(1.0);
        let screen = self.hud.get_size();
        let Some(stage) = &mut self.stage else {
            return;
        };
        if let Some(mirror) = &mut stage.world.mirror {
            mirror.follow(&self.camera, screen);
        }
        if let Some(snow) = &mut stage.world.snowfall {
            // Ahead of the camera, further at speed, so there is always snow
            // to drive into.
            let ahead = self.camera_heading * 8.0 + stage.car.vel * 0.7;
            snow.set_global_position(self.camera.get_global_position() + vector(ahead));
        }
        if let Some(blur) = &mut self.blur {
            blur.update(
                &self.settings,
                &self.camera,
                stage.view.root.get_global_transform(),
                stage.car.vel.length(),
                delta,
            );
        }
    }

    fn move_camera(&mut self, blend: f32, delta: f32) {
        let Some(stage) = &self.stage else {
            return;
        };
        let car = &stage.car;
        let pos = stage.last_car.pos.lerp(car.pos, blend);
        let rot = stage.last_car.rot.slerp(car.rot, blend);
        let speed = car.vel.length();
        let fast = smoothstep(8.0, 45.0, speed);
        self.camera_shake *= (-6.0 * delta).exp();
        let clock = stage.time * 40.0;
        let shake = Vec3::new(clock.sin(), (clock * 1.3).cos(), 0.0) * self.camera_shake * 0.25;
        self.camera.set_fov(lerp(64.0, 80.0, fast));

        if self.switches.orbit {
            let angle = 0.6 + godot::classes::Engine::singleton().get_process_frames() as f32 * 0.7;
            let eye = pos + Vec3::new(angle.sin() * 4.6, 1.1, angle.cos() * 4.6);
            self.camera.set_fov(50.0);
            self.camera.look_at_from_position(vector(eye), vector(pos));
            return;
        }
        if self.switches.look != 0.0 {
            // Towards one side of the road, from above the far side of the car.
            let turn = racer_core::glam::Quat::from_rotation_y(self.switches.look);
            let way = turn * rot * Vec3::NEG_Z;
            let eye = pos - way * 6.0 + Vec3::Y * 2.4;
            self.camera
                .look_at_from_position(vector(eye), vector(eye + way * 10.0 - Vec3::Y));
            return;
        }
        if self.view == View::Bonnet {
            let eye = pos + rot * (Vec3::new(0.0, 0.62, -0.55) + shake * 0.4);
            let ahead = rot * Vec3::new(0.0, -0.06, -1.0);
            self.camera
                .look_at_from_position_ex(vector(eye), vector(eye + ahead * 10.0))
                .up(vector(rot * Vec3::Y))
                .done();
            return;
        }

        // Follow a blend of where the car points and where it is going, so
        // slides show off the car's side without losing sight of the road.
        let flat = |v: Vec3| v.with_y(0.0).normalize_or_zero();
        let nose = flat(rot * Vec3::NEG_Z);
        let moving = smoothstep(3.0, 12.0, speed) * f32::from(u8::from(car.gear > 0));
        let wanted = (nose + flat(car.vel) * 0.9 * moving).normalize_or(nose);
        let follow = 1.0 - (-7.0 * delta).exp();
        self.camera_heading = self.camera_heading.lerp(wanted, follow).normalize_or(nose);

        let (back, above) = if self.view == View::Far {
            (7.6, 2.9)
        } else {
            (5.3, 2.0)
        };
        let mut eye = pos - self.camera_heading * (back - 0.5 * fast) + Vec3::Y * above + shake;
        eye.y = eye.y.max(stage.track.height(eye.x, eye.z) + 0.9);
        let target = pos + self.camera_heading * 3.5 + Vec3::Y * 0.35;
        self.camera
            .look_at_from_position(vector(eye), vector(target));
    }

    fn show_hud(&mut self) {
        let size = self.hud.get_size();
        let inset = side_inset(size);
        self.input.arrange(size, inset);
        let Some(stage) = &mut self.stage else {
            return;
        };
        if stage
            .split_shown
            .is_some_and(|(_, until)| stage.time > until)
        {
            stage.split_shown = None;
        }
        let message = match self.phase {
            Phase::Countdown(left) => format!("{:.0}", left.ceil()),
            Phase::Racing if stage.time < 0.9 => "Go!".into(),
            _ => String::new(),
        };
        let touch = self.input.touch && self.phase != Phase::Finished;
        let buttons = if touch {
            let layout = &self.input.layout;
            layout
                .iter()
                .map(|spot| (*spot, self.input.is_touched(spot.button)))
                .collect()
        } else {
            Vec::new()
        };
        let state = HudState {
            visible: true,
            notes: if self.menu.is_visible() {
                Vec::new()
            } else {
                stage.track.notes.clone()
            },
            progress: stage.progress,
            start: stage.track.start,
            finish: stage.track.finish,
            time: stage.time,
            best: stage.best.total(),
            split: stage.split_shown.map(|(difference, _)| difference),
            speed_kmh: stage.car.speed() * 3.6,
            gear: stage.car.gear,
            revs: stage.car.rpm / stage.car.spec.redline,
            damage: broken_parts(&stage.car.damage),
            message,
            buttons,
            sliders: touch.then_some([self.input.steer, self.input.pedal]),
            inset,
        };
        self.hud.bind_mut().show(state);
    }
}

/// Parts with damage worth mentioning.
fn broken_parts(damage: &Damage) -> Vec<(&'static str, f32)> {
    let wheels = [
        "Front left wheel",
        "Front right wheel",
        "Rear left wheel",
        "Rear right wheel",
    ];
    std::iter::once(("Engine", damage.engine))
        .chain(wheels.into_iter().zip(damage.wheels))
        .filter(|(_, share)| *share >= 0.05)
        .collect()
}

/// Width lost to camera cut-outs on either side, in interface units.
fn side_inset(size: Vector2) -> f32 {
    if !Os::singleton().has_feature("mobile") {
        return 0.0;
    }
    let display = DisplayServer::singleton();
    let window = display.window_get_size();
    let safe = display.get_display_safe_area();
    let left = safe.position.x;
    let right = window.x - (safe.position.x + safe.size.x);
    let scale = size.x / (window.x.max(1) as f32);
    (left.max(right).max(0) as f32 * scale).min(size.x * 0.1)
}
