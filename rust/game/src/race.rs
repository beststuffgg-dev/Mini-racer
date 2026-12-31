//! Runs a rally stage from countdown to finish.

use godot::classes::notify::Node3DNotification;
use godot::classes::viewport::{Msaa, ScreenSpaceAa};
use godot::classes::{
    AudioStreamPlayer, AudioStreamWav, Camera3D, Control, DisplayServer, INode3D, InputEvent,
    Node3D, Os,
};
use godot::prelude::*;
use racer_core::code;
use racer_core::drag::Habits;
use racer_core::driver::Driver;
use racer_core::rng::Rng;
use racer_core::sound;
use racer_core::track::{Event, LAPS};
use racer_core::vehicle::{Controls, DT, Damage};

use crate::camera::{Rig, Shot};
use crate::controls::{self, PlayerInput, TouchButton};
use crate::convert::{self, vector};
use crate::crash::Lookout;
use crate::effects::MotionBlur;
use crate::hud::{ByHand, Hud, HudState, Lamps, Standing};
use crate::menu::{Choice, Menu};
use crate::pace::{self, Pace, Watch};
use crate::records::{self, format_time};
use crate::results::Results;
use crate::settings::{Quality, Settings, course_name};
use crate::stage::{Stage, Turn};
use crate::switches::Switches;

/// A moment to look around, and then three beeps a second apart.
const COUNTDOWN: f32 = 3.8;

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    /// Behind the main menu.
    Title,
    /// Waits a couple of frames so the loading message gets drawn.
    Loading(u32),
    /// Draws everything there is once, still behind the loading screen. The
    /// graphics driver prepares each thing the first time it is drawn, which
    /// would otherwise stall the drive.
    Rehearsing(usize),
    Countdown(f32),
    Racing,
    Finished,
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
    menu_root: OnEditor<Gd<Control>>,
    #[export]
    beeper: OnEditor<Gd<AudioStreamPlayer>>,
    /// For each lamp, and for the start.
    beeps: Option<[Gd<AudioStreamWav>; 2]>,

    menu: Option<Menu>,
    phase: Phase,
    /// In the main menu, or loading a stage to show behind it.
    at_title: bool,
    paused: bool,
    seed: u32,
    /// Asked for the next gear since the last step.
    shift: bool,
    stage: Option<Stage>,
    input: PlayerInput,
    switches: Switches,
    settings: Settings,
    blur: Option<MotionBlur>,
    pace: Pace,
    lookout: Lookout,
    rig: Rig,
    unspent: f32,
    watch: Watch,
    base: Base<Node3D>,
}

#[godot_api]
impl INode3D for Race {
    fn init(base: Base<Node3D>) -> Self {
        Self {
            camera: OnEditor::default(),
            hud: OnEditor::default(),
            loading: OnEditor::default(),
            menu_root: OnEditor::default(),
            beeper: OnEditor::default(),
            beeps: None,
            menu: None,
            phase: Phase::Loading(3),
            at_title: true,
            paused: false,
            seed: 1,
            shift: false,
            stage: None,
            input: PlayerInput::new(),
            switches: Switches::default(),
            settings: Settings::load(),
            blur: None,
            pace: Pace::new(),
            lookout: Lookout::new(),
            rig: Rig::default(),
            unspent: 0.0,
            watch: Watch::default(),
            base,
        }
    }

    fn ready(&mut self) {
        controls::register_actions();
        self.switches = Switches::read();
        self.settings = Settings::load();
        self.settings.season = self.switches.season.unwrap_or(self.settings.season);
        if self.lookout.careful() {
            self.settings.quality = Quality::Low;
            self.settings.save();
        }
        self.settings.quality = self.switches.quality.unwrap_or(self.settings.quality);
        self.settings.course = self.switches.course.unwrap_or(self.settings.course);
        self.settings.car = self.switches.car.unwrap_or(self.settings.car);
        self.beeps = Some(
            [(620.0, 0.22), (1240.0, 0.75)]
                .map(|(pitch, seconds)| convert::sound(&sound::beep(pitch, seconds), false)),
        );
        self.blur = Some(MotionBlur::new(&mut self.camera));
        self.seed = self.switches.seed.unwrap_or(1);
        self.input.touch |= self.switches.touch;
        self.at_title =
            !(self.switches.demo || self.switches.crash || self.switches.start_at.is_some());
        let mut menu = Menu::new(&self.menu_root, &self.to_gd());
        menu.show_settings(&self.settings);
        menu.show_code(&code::encode(self.event()));
        self.menu = Some(menu);
    }

    fn input(&mut self, event: Gd<InputEvent>) {
        let touched = self.input.handle(&event);
        if self.menu().is_open() {
            if event.is_action_pressed(controls::PAUSE) && !self.menu().back() && self.paused {
                self.set_paused(false);
            }
            return;
        }
        if matches!(self.phase, Phase::Loading(_) | Phase::Rehearsing(_)) {
            return;
        }
        let pressed = |name: &str, button| event.is_action_pressed(name) || touched == Some(button);
        if pressed(controls::PAUSE, TouchButton::Pause) {
            self.set_paused(true);
        } else if pressed(controls::CAMERA, TouchButton::Camera) {
            self.rig.next_view();
        } else if pressed(controls::SHIFT, TouchButton::Shift) {
            self.shift = true;
        } else if pressed(controls::RESET, TouchButton::Reset) && self.phase == Phase::Racing {
            self.put_back_on_road();
        }
    }

    fn on_notification(&mut self, what: Node3DNotification) {
        let leaving = [
            Node3DNotification::WM_GO_BACK_REQUEST,
            Node3DNotification::APPLICATION_PAUSED,
        ];
        if what == Node3DNotification::APPLICATION_PAUSED {
            self.lookout.all_well();
        }
        if self.phase == Phase::Title && what == Node3DNotification::WM_GO_BACK_REQUEST {
            if !self.menu().back() {
                self.choose(Choice::Quit);
            }
        } else if leaving.contains(&what)
            && matches!(self.phase, Phase::Racing | Phase::Countdown(_))
        {
            self.set_paused(true);
        }
    }

    fn process(&mut self, delta: f64) {
        let delta = (delta as f32).min(0.1);
        self.lookout.watch(delta);
        match self.phase {
            Phase::Loading(0) => {
                self.lookout.step("building the road");
                self.start_stage();
            }
            Phase::Loading(frames) => {
                self.phase = Phase::Loading(frames - 1);
                return;
            }
            Phase::Rehearsing(frame) => {
                self.rehearse(frame);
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
            let shift = controls.shift || std::mem::take(&mut self.shift);
            self.step(&Controls { shift, ..controls });
        }
        self.show_frame(&controls, delta);
    }
}

impl Race {
    fn menu(&mut self) -> &mut Menu {
        self.menu.as_mut().expect("made when the game starts")
    }

    /// Carries out what was picked in the menu.
    pub fn choose(&mut self, choice: Choice) {
        match choice {
            Choice::Go if self.at_title => {
                self.at_title = false;
                self.menu().close();
                self.line_up();
            }
            Choice::Go => self.set_paused(false),
            Choice::Restart => self.load(self.seed),
            Choice::NewStage => {
                let now = godot::classes::Time::singleton().get_ticks_usec();
                self.load(1 + Rng::new(now).below(code::LAST_SEED as usize) as u32);
            }
            Choice::Course(course) => self.change(|settings| settings.course = course),
            Choice::Car(car) => self.change(|settings| settings.car = car),
            Choice::Season(season) => self.change(|settings| settings.season = season),
            Choice::PickRace => self.menu().open_race(),
            Choice::PickCar => self.menu().open_car(),
            Choice::Settings => {
                let note = if self.at_title {
                    String::new()
                } else {
                    format!(
                        "{:.0} fps at {:.0}% resolution. Changing graphics starts the race again.",
                        self.pace.fps,
                        self.render_scale() * 100.0
                    )
                };
                self.menu().open_settings(&note);
            }
            Choice::Quality(quality) => {
                self.pace = Pace::new();
                self.change(|settings| settings.quality = quality);
            }
            Choice::MotionBlur(on) => {
                self.settings.motion_blur = on;
                self.settings_changed();
            }
            Choice::Back => {
                self.menu().back();
            }
            Choice::CopyReport => self.menu().copy_report(),
            Choice::MainMenu => {
                self.at_title = true;
                self.load(self.seed);
            }
            Choice::Quit => {
                self.lookout.all_well();
                self.base().get_tree().quit();
            }
        }
    }

    /// Builds the road again if the change made any difference.
    fn change(&mut self, change: impl FnOnce(&mut Settings)) {
        let before = self.settings;
        change(&mut self.settings);
        self.settings_changed();
        if self.settings != before {
            self.load(self.seed);
        }
    }

    fn event(&self) -> Event {
        Event {
            course: self.settings.course,
            seed: self.seed,
            season: self.settings.season,
        }
    }

    /// Goes to the race whose code was typed in.
    pub fn enter_code(&mut self, text: &str) {
        if let Some(event) = code::decode(text) {
            self.settings.course = event.course;
            self.settings.season = event.season;
            self.settings_changed();
            self.load(event.seed);
        } else {
            self.menu().refuse_code();
        }
    }

    fn load(&mut self, seed: u32) {
        self.seed = seed;
        let code = code::encode(self.event());
        self.menu().show_code(&code);
        self.menu().close();
        self.loading.set_visible(true);
        self.hud.set_visible(false);
        self.paused = false;
        if let Some(mut stage) = self.stage.take() {
            stage.root.queue_free();
        }
        self.phase = Phase::Loading(3);
    }

    fn start_stage(&mut self) {
        self.apply_quality();
        let began = std::time::Instant::now();
        let stage = Stage::build(self.event(), &self.settings, self.switches.start_at);
        self.base_mut().add_child(&stage.root);
        self.rig.heading = stage.car.forward();
        self.stage = Some(stage);
        if self.switches.stats {
            godot_print!("Stage made in {} ms", began.elapsed().as_millis());
        }
        self.phase = Phase::Rehearsing(0);
    }

    fn rehearse(&mut self, frame: usize) {
        const FRAMES_EACH: usize = 3;
        self.lookout.step(&format!("preparing view {frame}"));
        let Some(stage) = &mut self.stage else {
            return;
        };
        let sights = if self.lookout.careful() {
            Vec::new()
        } else {
            stage.sights()
        };
        let Some((eye, target)) = sights.get(frame / FRAMES_EACH).copied() else {
            stage.line_up();
            self.begin();
            return;
        };
        stage.rehearse(frame);
        self.camera
            .look_at_from_position(vector(eye), vector(target));
        self.update_effects(DT);
        if let Some(blur) = &mut self.blur {
            // Without it the frame is put together differently, which takes
            // preparing as well.
            if frame % FRAMES_EACH == FRAMES_EACH - 1 {
                blur.cut();
            } else {
                blur.rehearse();
            }
        }
        self.hud.set_visible(true);
        self.show_hud();
        self.phase = Phase::Rehearsing(frame + 1);
    }

    /// Lifts the loading screen.
    fn begin(&mut self) {
        self.hud.set_visible(false);
        self.loading.set_visible(false);
        self.unspent = 0.0;
        if let Some(blur) = &mut self.blur {
            blur.cut();
        }
        if self.at_title {
            self.phase = Phase::Title;
            let best = records::best(self.event(), self.settings.car).total();
            let name = self.name();
            let crash = self.lookout.report();
            self.lookout.step("showing the menu");
            self.menu().open_home(&name, best.map(format_time));
            if let Some(crash) = crash {
                self.menu().tell_of_crash(crash);
            }
        } else {
            self.line_up();
        }
    }

    fn name(&self) -> String {
        let kind = course_name(self.settings.course);
        format!("{kind} {}", self.seed)
    }

    /// Puts the car on the start line, with the clock about to run.
    fn line_up(&mut self) {
        self.lookout.step("driving");
        self.hud.set_visible(true);
        if let Some(blur) = &mut self.blur {
            blur.cut();
        }
        self.shift = false;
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
        let by_hand = stage.car.gearbox.is_some();
        match self.phase {
            Phase::Racing | Phase::Countdown(_) if self.switches.demo && by_hand => {
                let since = (self.phase == Phase::Racing).then_some(stage.time);
                Habits::PERFECT.drive(&stage.car, &stage.track, stage.lane(), since)
            }
            // The space bar is for changing gear here.
            Phase::Racing | Phase::Countdown(_) if by_hand && !self.switches.crash => Controls {
                handbrake: self.phase != Phase::Racing,
                ..self.input.read()
            },
            Phase::Racing if self.switches.crash => Controls {
                throttle: 1.0,
                ..Default::default()
            },
            Phase::Racing if self.switches.demo => Driver {
                skill: 0.56,
                lane: 0.0,
            }
            .drive(&stage.car, &stage.track),
            Phase::Racing => self.input.read(),
            // Roll to a stop under control after the finish.
            Phase::Finished if stage.car.speed() > 2.0 => Controls {
                throttle: 0.0,
                brake: 0.5,
                ..Driver {
                    skill: 0.5,
                    lane: if by_hand { stage.lane() } else { 0.0 },
                }
                .drive(&stage.car, &stage.track)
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
            self.beep(true);
        } else {
            if lamps_lit(now) > lamps_lit(left) {
                self.beep(false);
            }
            self.phase = Phase::Countdown(now);
        }
    }

    fn beep(&mut self, start: bool) {
        if let Some(beeps) = &self.beeps {
            self.beeper.set_stream(&beeps[usize::from(start)]);
            self.beeper.play();
        }
    }

    /// One physics step, plus what comes of it.
    fn step(&mut self, controls: &Controls) {
        let Some(stage) = &mut self.stage else {
            return;
        };
        let under_way = matches!(self.phase, Phase::Racing | Phase::Finished);
        let hit = stage.drive(controls, under_way);
        self.rig.shake = self.rig.shake.max(hit.sqrt() * 0.5);
        if self.phase != Phase::Racing {
            return;
        }
        match stage.judge() {
            None => {}
            Some(Turn::Lost) => self.put_back_on_road(),
            Some(Turn::EngineDied) => self.finish(&Results::broken_down()),
            Some(Turn::Finished) => {
                let results = Results::of(stage);
                if stage.best.total().is_none_or(|best| stage.time < best) && !self.switches.demo {
                    records::save(stage.event, stage.model, &stage.splits, &stage.recording);
                }
                let time = format_time(stage.time);
                godot_print!("{} finished in {time}", self.name());
                self.finish(&results);
            }
        }
    }

    fn finish(&mut self, results: &Results) {
        self.phase = Phase::Finished;
        self.hud.set_visible(false);
        self.input.let_go_of_all();
        self.menu().open_results(results);
    }

    fn put_back_on_road(&mut self) {
        if let Some(stage) = &mut self.stage {
            stage.put_back_on_road();
            self.rig.heading = stage.car.forward();
        }
        if let Some(blur) = &mut self.blur {
            blur.cut();
        }
    }

    fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
        self.hud.set_visible(!paused);
        if paused {
            if let Some(stage) = &mut self.stage {
                stage.mute();
            }
            let name = self.name();
            self.input.let_go_of_all();
            self.menu().open_paused(&name);
        } else {
            self.menu().close();
        }
    }

    fn settings_changed(&mut self) {
        self.settings.save();
        let settings = self.settings;
        self.menu().show_settings(&settings);
    }

    fn render_scale(&self) -> f32 {
        self.settings.quality.render_scale() - self.pace.drop
    }

    fn apply_quality(&mut self) {
        let quality = self.settings.quality;
        self.pace.waiting = false;
        let scale = self.render_scale();
        if let Some(mut screen) = self.base().get_viewport() {
            screen.set_scaling_3d_scale(scale);
            // Godot's phone renderer sets this up in a way that the rules of
            // Vulkan forbid. Phones smooth the finished picture instead.
            let smooth = quality != Quality::Low;
            let desktop = Quality::desktop_renderer();
            screen.set_msaa_3d(if smooth && desktop {
                Msaa::MSAA_2X
            } else {
                Msaa::DISABLED
            });
            screen.set_screen_space_aa(if smooth && !desktop {
                ScreenSpaceAa::FXAA
            } else {
                ScreenSpaceAa::DISABLED
            });
        }
    }

    fn show_frame(&mut self, controls: &Controls, delta: f32) {
        let blend = self.unspent / DT;
        let Some(stage) = &mut self.stage else {
            return;
        };
        let ghost_time = match self.phase {
            Phase::Countdown(_) => Some(stage.time),
            Phase::Racing => Some(stage.time + self.unspent),
            _ => None,
        };
        stage.show(controls, blend, ghost_time, delta);
        self.move_camera(blend, delta);
        self.update_effects(delta);
        if self.phase != Phase::Title {
            self.show_hud();
        }
    }

    /// Everything that follows the camera, once it is in place.
    fn update_effects(&mut self, delta: f32) {
        if self.switches.stats
            && godot::classes::Engine::singleton()
                .get_process_frames()
                .is_multiple_of(10)
            && let Some(mut screen) = self.base().get_viewport()
        {
            godot_print!("{}", pace::frame_cost(&mut screen));
        }
        if self.switches.stats
            && let Some(stall) = self.watch.look()
        {
            let at = self.stage.as_ref().map_or(0.0, |s| s.progress);
            godot_print!("At {at:.0} m a {stall}");
        }
        if !matches!(self.phase, Phase::Rehearsing(_)) {
            self.pace.measure(delta);
            // A quality set by a switch is for testing, and stays as it is.
            if self.switches.quality.is_none() {
                self.pace.ease(delta);
            }
        }
        let screen = self.hud.get_size();
        let Some(stage) = &mut self.stage else {
            return;
        };
        if let Some(mirror) = &mut stage.world.mirror {
            mirror.follow(&self.camera, screen);
        }
        if let Some(snow) = &mut stage.world.falling {
            // Ahead of the camera, further at speed, so there is always snow
            // to drive into.
            let ahead = self.rig.heading * 8.0 + stage.car.vel * 0.7;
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
        let shot = Shot {
            last: &stage.last_car,
            car: &stage.car,
            blend,
            track: &stage.track,
            clock: stage.time,
        };
        if self.phase == Phase::Title {
            self.rig.show_off(&mut self.camera, &shot);
        } else if !self.switches.point_camera(&mut self.camera, &shot) {
            self.rig.follow(&mut self.camera, &shot, delta);
        }
    }

    fn show_hud(&mut self) {
        let size = self.hud.get_size();
        let inset = side_inset(size);
        let menu_open = self.menu().is_open();
        let Some(stage) = &mut self.stage else {
            return;
        };
        self.input.arrange(size, inset, stage.car.gearbox.is_some());
        let lamps = match self.phase {
            Phase::Countdown(left) => Some(Lamps::Counting(lamps_lit(left))),
            Phase::Racing if stage.time < 1.0 => Some(Lamps::Go),
            _ => None,
        };
        let message = if matches!(lamps, Some(Lamps::Go)) {
            "Go!".into()
        } else {
            String::new()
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
            notes: if menu_open {
                Vec::new()
            } else {
                let ahead = stage.track.notes_ahead(stage.progress + 2.0, 418.0);
                ahead.take(4).collect()
            },
            standing: stage.field.as_ref().map(|(field, _)| Standing {
                place: stage.place,
                lap: (stage.event.course.goes_round())
                    .then(|| (stage.splits.0.len() as u32 + 1).min(LAPS)),
                rivals: field.rivals.iter().map(|r| r.progress).collect(),
            }),
            progress: stage.progress,
            start: stage.track.start,
            finish: stage.track.finish,
            time: stage.time,
            best: stage.best.total(),
            split: stage.split(),
            speed_kmh: stage.car.speed() * 3.6,
            gear: stage.car.gear,
            revs: stage.car.rpm / stage.car.spec.redline,
            by_hand: stage.car.gearbox.as_ref().map(ByHand::of),
            damage: broken_parts(&stage.car.damage),
            lamps,
            message,
            buttons,
            sliders: touch.then_some([self.input.steer, self.input.pedal]),
            inset,
        };
        self.hud.bind_mut().show(state);
    }
}

/// Red lamps on with this many seconds to go.
fn lamps_lit(left: f32) -> usize {
    (4.0 - left.ceil()).clamp(0.0, 3.0) as usize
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
