//! Runs a rally stage from countdown to finish.

mod choices;
mod readout;

use godot::classes::notify::Node3DNotification;
use godot::classes::viewport::{Msaa, ScreenSpaceAa};
use godot::classes::{
    AudioStreamPlayer, AudioStreamWav, Camera3D, Control, Engine, INode3D, InputEvent, Label,
    Node3D,
};
use godot::prelude::*;
use racer_core::career::{Career, Entry};
use racer_core::code;
use racer_core::drag::Habits;
use racer_core::driver::Driver;
use racer_core::interior::Cockpit;
use racer_core::lerp;
use racer_core::sound;
use racer_core::track::Event;
use racer_core::vehicle::{Controls, DT};

use crate::assembly::{Assembly, Setup};
use crate::camera::{Rig, Shot};
use crate::controls::{self, PlayerInput, TouchButton};
use crate::convert::{self, vector};
use crate::crash::Lookout;
use crate::effects::MotionBlur;
use crate::haptics::Haptics;
use crate::hud::Hud;
use crate::loading::Loading;
use crate::menu::{Choice, Menu};
use crate::pace::{self, Pace, Watch};
use crate::profile;
use crate::radio::{self, Radio};
use crate::records::{self, format_time};
use crate::results::Results;
use crate::settings::{
    Quality, Resolution, Settings, conditions, course_name, rules, season_name, setting,
};
use crate::stage::{Stage, Turn};
use crate::switches::Switches;
use crate::ui_scale::Sizer;

/// Share of the loading that goes into putting the race together. The rest is
/// the rehearsal.
const ASSEMBLY: f32 = 0.7;
/// A moment to look around, and then three beeps a second apart.
const COUNTDOWN: f32 = 3.8;

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    /// Behind the main menu.
    Title,
    /// Waits a couple of frames so the loading message gets drawn.
    Loading(u32),
    /// A piece of the race every frame.
    Assembling,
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
    radio: Option<Radio>,

    menu: Option<Menu>,
    phase: Phase,
    /// In the main menu, or loading a stage to show behind it.
    at_title: bool,
    paused: bool,
    seed: u32,
    /// The career event that is picked or driven, if it is one.
    entry: Option<Entry>,
    career: Career,
    assembly: Option<Assembly>,
    /// Asked for the next gear since the last step.
    shift: bool,
    stage: Option<Stage>,
    input: PlayerInput,
    switches: Switches,
    settings: Settings,
    blur: Option<MotionBlur>,
    sizer: Sizer,
    pace: Pace,
    lookout: Lookout,
    haptics: Haptics,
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
            radio: None,
            menu: None,
            phase: Phase::Loading(3),
            at_title: true,
            paused: false,
            seed: 1,
            entry: None,
            career: Career::default(),
            assembly: None,
            shift: false,
            stage: None,
            input: PlayerInput::new(),
            switches: Switches::default(),
            settings: Settings::load(),
            blur: None,
            sizer: Sizer::default(),
            pace: Pace::new(),
            lookout: Lookout::new(),
            haptics: Haptics::default(),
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
        if self.switches.course.is_some() {
            let usual = self.settings.course.is_nocturnal();
            self.settings.night = usual != self.switches.unusual;
        }
        self.beeps = Some(
            [(620.0, 0.22), (1240.0, 0.75)]
                .map(|(pitch, seconds)| convert::sound(&sound::beep(pitch, seconds), false)),
        );
        radio::add_channels();
        self.beeper.set_bus(radio::CAR);
        let radio = Radio::new();
        self.base_mut().add_child(&radio.player);
        self.radio = Some(radio);
        self.blur = Some(MotionBlur::new(&mut self.camera));
        if self.switches.inside {
            self.rig.sit_inside();
        } else if self.switches.bonnet {
            self.rig.look_over_bonnet();
        }
        self.seed = self.switches.seed.unwrap_or(1);
        self.entry = self.switches.entry;
        self.career = profile::load();
        self.input.touch |= self.switches.touch;
        self.at_title =
            !(self.switches.demo || self.switches.crash || self.switches.start_at.is_some());
        self.menu = Some(Menu::new(&self.menu_root, &self.to_gd()));
        self.radio
            .as_mut()
            .expect("made just now")
            .obey(&self.settings);
        self.refresh();
        self.start_loading();
    }

    fn input(&mut self, event: Gd<InputEvent>) {
        let touched = self.input.handle(&event);
        if self.menu().is_open() {
            if event.is_action_pressed(controls::PAUSE) && !self.menu().back() && self.paused {
                self.set_paused(false);
            }
            return;
        }
        if self.is_loading() {
            return;
        }
        let pressed = |name: &str, button| event.is_action_pressed(name) || touched == Some(button);
        if pressed(controls::PAUSE, TouchButton::Pause) {
            self.set_paused(true);
        } else if pressed(controls::CAMERA, TouchButton::Camera) {
            self.rig.next_view();
        } else if pressed(controls::RADIO, TouchButton::Radio) {
            self.choose(Choice::StepStation(1));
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
        if [
            Node3DNotification::APPLICATION_PAUSED,
            Node3DNotification::WM_CLOSE_REQUEST,
        ]
        .contains(&what)
        {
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
        self.play_radio(delta);
        self.fit_ui();
        match self.phase {
            Phase::Loading(0) => {
                self.apply_quality();
                let filmed = !Engine::singleton().get_write_movie_path().is_empty();
                let wait = filmed || self.switches.demo;
                let assembly = Assembly::start(self.setup(), self.switches.start_at, wait);
                self.assembly = Some(assembly);
                self.phase = Phase::Assembling;
                self.assemble();
                return;
            }
            Phase::Assembling => {
                self.assemble();
                return;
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
        self.input.relax(delta);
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

    fn play_radio(&mut self, delta: f32) {
        if let Some(radio) = &mut self.radio {
            radio.play(delta);
            let playing = radio.playing();
            self.menu().show_radio(playing);
        }
    }

    fn event(&self) -> Event {
        self.entry.map_or(
            Event {
                course: self.settings.course,
                seed: self.seed,
                season: self.settings.season,
                night: self.settings.night,
            },
            Entry::event,
        )
    }

    /// What to race next. Outside the career, any car can be tried.
    fn setup(&self) -> Setup {
        let car = self.settings.car;
        let model = self.entry.map_or(car, |_| self.career.ready_car(car));
        Setup {
            event: self.event(),
            entry: self.entry,
            stars: self.entry.map_or(0, |entry| self.career.stars(entry)),
            model,
            owned: self.career.owned(model).copied().unwrap_or_default(),
            quality: self.settings.quality,
        }
    }

    /// Brings the menu, and the car behind it, up to date.
    fn refresh(&mut self) {
        let (settings, setup) = (self.settings, self.setup());
        let name = self.name();
        let career = self.career.clone();
        let best = records::best(setup.event, setup.model).total();
        self.input.steering = settings.steering;
        self.input.swapped = settings.swapped;
        let menu = self.menu();
        menu.show_settings(&settings, setup.event);
        menu.show_code(&code::encode(setup.event));
        menu.show_race(&name, setup.model, best.map(format_time));
        menu.career.show(&career, settings.car);
        if self.phase == Phase::Title
            && let Some(stage) = &mut self.stage
        {
            stage.show_car(&setup);
        }
    }

    /// Leaves the main menu for the race that was picked.
    fn start(&mut self) {
        self.at_title = false;
        let setup = self.setup();
        if self.stage.as_ref().is_some_and(|stage| stage.suits(&setup)) {
            self.menu().close();
            self.line_up();
        } else {
            self.load();
        }
    }

    fn load(&mut self) {
        self.menu().close();
        self.hud.set_visible(false);
        self.paused = false;
        self.hush_radio(false);
        if let Some(mut stage) = self.stage.take() {
            stage.root.queue_free();
        }
        self.start_loading();
    }

    fn start_loading(&mut self) {
        let setup = self.setup();
        let event = setup.event;
        self.loading.set_visible(true);
        self.road().bind_mut().begin(setup.shape());
        self.write("%LoadingName", &self.name());
        let about = format!("{} {}", rules(event.course), conditions(event));
        self.write("%LoadingAbout", &about);
        self.write("%LoadingStep", "Getting ready");
        self.phase = Phase::Loading(3);
    }

    fn road(&self) -> Gd<Loading> {
        self.base().get_node_as("%Road")
    }

    fn write(&self, label: &str, text: &str) {
        self.base().get_node_as::<Label>(label).set_text(text);
    }

    fn is_loading(&self) -> bool {
        matches!(
            self.phase,
            Phase::Loading(_) | Phase::Assembling | Phase::Rehearsing(_)
        )
    }

    /// Does the next piece of work, and announces the one after it.
    fn assemble(&mut self) {
        let Some(assembly) = &mut self.assembly else {
            return;
        };
        let began = std::time::Instant::now();
        let doing = assembly.says();
        let stage = assembly.step();
        let (done, says) = (assembly.steps_done(), assembly.says());
        if self.switches.stats && began.elapsed().as_millis() > 3 {
            godot_print!("{doing}: {} ms", began.elapsed().as_millis());
        }
        self.show_progress(done as f32 / Assembly::STEPS as f32 * ASSEMBLY, &says);
        if let Some(stage) = stage {
            self.assembly = None;
            self.base_mut().add_child(&stage.root);
            self.rig.heading = stage.car.forward();
            self.stage = Some(stage);
            self.phase = Phase::Rehearsing(0);
        }
    }

    fn show_progress(&mut self, share: f32, says: &str) {
        self.road().bind_mut().reach(share);
        let label = self.base().get_node_as::<Label>("%LoadingStep");
        if label.get_text() != says && !says.is_empty() {
            self.write("%LoadingStep", says);
            self.lookout.step(says);
        }
    }

    fn rehearse(&mut self, frame: usize) {
        const FRAMES_EACH: usize = 3;
        let careful = self.lookout.careful();
        let Some(stage) = &self.stage else {
            return;
        };
        let sights = if careful { Vec::new() } else { stage.sights() };
        let views = sights.len();
        if frame < views * FRAMES_EACH {
            let view = frame / FRAMES_EACH + 1;
            let share = frame as f32 / (views * FRAMES_EACH) as f32;
            let says = format!("Warming up the engine, {view} of {views}");
            self.show_progress(lerp(ASSEMBLY, 1.0, share), &says);
        }
        let Some(stage) = &mut self.stage else {
            return;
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
            let crash = self.lookout.report();
            self.lookout.step("showing the menu");
            self.refresh();
            self.menu().open_home();
            if let Some(crash) = crash {
                self.menu().tell_of_crash(crash);
            }
        } else {
            self.line_up();
        }
    }

    fn name(&self) -> String {
        let event = self.event();
        let kind = course_name(event.course);
        match self.entry {
            Some(_) => format!("{kind}, {}", setting(event)),
            // Only a time that is not the usual one is worth a word.
            None if event.at_usual_time() => {
                format!("{kind} {}, {}", event.seed, season_name(event.season))
            }
            None => format!("{kind} {}, {}", event.seed, setting(event)),
        }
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
        if !self.switches.demo {
            self.haptics.follow(
                &stage.car,
                hit,
                DT,
                self.input.hands(),
                self.settings.vibration,
            );
        }
        match stage.judge() {
            None => {}
            Some(Turn::Lost) => self.put_back_on_road(),
            Some(Turn::EngineDied) => self.finish(Results::broken_down()),
            Some(Turn::Finished) => {
                let mut results = Results::of(stage);
                let stars = stage.targets.stars(stage.time);
                results.rate(stars, &stage.targets);
                if let Some(entry) = stage.entry() {
                    let (place, damage) = (stage.final_place(), &stage.car.damage);
                    let payout = self.career.finish(entry, place, stage.time, damage);
                    results.pay(payout, self.career.credits);
                } else {
                    let prize = stage.worth * stars as u32;
                    self.career.earn(prize);
                    results.pay_outside(prize, stars, self.career.credits);
                }
                profile::save(&self.career);
                if stage.best.total().is_none_or(|best| stage.time < best) && !self.switches.demo {
                    records::save(stage.event, stage.model, &stage.splits, &stage.recording);
                }
                let time = format_time(stage.time);
                godot_print!("{} finished in {time}", self.name());
                self.finish(results);
            }
        }
    }

    fn finish(&mut self, results: Results) {
        self.phase = Phase::Finished;
        self.hud.set_visible(false);
        self.input.let_go_of_all();
        let in_career = self.entry.is_some();
        self.menu().open_results(results, in_career);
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
        self.hush_radio(paused);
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

    fn hush_radio(&mut self, hushed: bool) {
        if let Some(radio) = &mut self.radio {
            radio.hush(hushed);
        }
    }

    fn fit_ui(&mut self) {
        if let Some(mut window) = self.base().get_window() {
            let mut sizer = std::mem::take(&mut self.sizer);
            sizer.update(&mut window, self.settings.ui_scale, self.menu());
            self.sizer = sizer;
        }
    }

    fn render_scale(&self) -> f32 {
        let fixed = self.settings.resolution.scale();
        fixed.unwrap_or(self.settings.quality.render_scale() - self.pace.drop)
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
        if self.switches.portrait {
            self.hud.set_visible(false);
        }
    }

    /// Everything that follows the camera, once it is in place.
    fn update_effects(&mut self, delta: f32) {
        if self.switches.stats
            && Engine::singleton().get_process_frames().is_multiple_of(10)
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
            if self.switches.quality.is_none() && self.settings.resolution == Resolution::Auto {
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
                stage.view.bounds(),
                stage.car.vel.length(),
                self.rig.inside(),
                delta,
            );
        }
    }

    fn move_camera(&mut self, blend: f32, delta: f32) {
        let Some(stage) = &self.stage else {
            return;
        };
        let shape = self.settings.car.shape();
        let shot = Shot {
            last: &stage.last_car,
            car: &stage.car,
            blend,
            track: &stage.track,
            clock: stage.time,
            bonnet: shape.bonnet_view(),
            driver: Cockpit::of(&shape).eye,
        };
        if self.phase == Phase::Title {
            self.rig.show_off(&mut self.camera, &shot);
        } else if !self.switches.point_camera(&mut self.camera, &shot) {
            self.rig.follow(&mut self.camera, &shot, delta);
        }
    }
}

/// Red lamps on with this many seconds to go.
fn lamps_lit(left: f32) -> usize {
    (4.0 - left.ceil()).clamp(0.0, 3.0) as usize
}
