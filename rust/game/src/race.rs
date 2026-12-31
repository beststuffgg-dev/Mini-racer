//! Runs a rally stage from countdown to finish.

use godot::classes::notify::Node3DNotification;
use godot::classes::viewport::{Msaa, ScreenSpaceAa};
use godot::classes::{
    AudioStreamPlayer, AudioStreamWav, Camera3D, Control, DisplayServer, INode3D, InputEvent,
    Node3D, Os,
};
use godot::prelude::*;
use racer_core::code;
use racer_core::driver::Driver;
use racer_core::field::{Field, grid_place};
use racer_core::ghost::Ghost;
use racer_core::glam::Vec3;
use racer_core::rng::Rng;
use racer_core::scenery::{ObstacleKind, Scenery};
use racer_core::sound;
use racer_core::track::{Course, Event, LAPS, Season, Track};
use racer_core::vehicle::{Car, Controls, DT, Damage, Impact};

use crate::camera::{Rig, Shot};
use crate::car_view::CarView;
use crate::controls::{self, PlayerInput, TouchButton};
use crate::convert::{self, vector};
use crate::crash::Lookout;
use crate::effects::MotionBlur;
use crate::ghost_view::GhostView;
use crate::hud::{Hud, HudState, Lamps, Standing};
use crate::menu::{Choice, Menu, Occasion};
use crate::pace::{self, Pace, Watch};
use crate::records::{self, Times, format_time};
use crate::rivals::RivalViews;
use crate::settings::{Quality, Settings};
use crate::switches::Switches;
use crate::trail::Trails;
use crate::world::World;

/// A moment to look around, and then three beeps a second apart.
const COUNTDOWN: f32 = 3.8;
const SPLITS: usize = 3;
const SPLIT_SHOWN_FOR: f32 = 4.0;
/// Jumping further ahead than this means cutting across the stage.
const LONGEST_CUT: f32 = 70.0;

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

fn ordinal(place: usize) -> String {
    let ending = match place {
        1 => "st",
        2 => "nd",
        3 => "rd",
        _ => "th",
    };
    format!("{place}{ending}")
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
    /// The best drive here so far, on show.
    ghost: Option<GhostView>,
    /// Those raced against, on circuits.
    field: Option<(Field, RivalViews)>,
    /// This drive.
    recording: Ghost,
    /// Where the car starts: distance along the road and metres to the right.
    start: (f32, f32),
    /// Among the rivals, 1 being first.
    place: usize,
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
        if self.lookout.crashed_while.is_some() {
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
            if event.is_action_pressed(controls::PAUSE) && self.paused {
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
            self.choose(Choice::Quit);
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
            self.step(&controls);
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
            Choice::Quality => {
                self.settings.quality = self.settings.quality.next();
                self.pace = Pace::new();
                self.settings_changed();
                self.load(self.seed);
            }
            Choice::MotionBlur => {
                self.settings.motion_blur = !self.settings.motion_blur;
                self.settings_changed();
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
            stage.world.root.queue_free();
            stage.view.root.queue_free();
            stage.trails.root.queue_free();
            stage.view.debris().clone().queue_free();
            if let Some(ghost) = &mut stage.ghost {
                ghost.root.queue_free();
            }
            if let Some((_, rivals)) = &mut stage.field {
                rivals.root.queue_free();
            }
        }
        self.phase = Phase::Loading(3);
    }

    fn start_stage(&mut self) {
        let Settings {
            car: model,
            season,
            quality,
            ..
        } = self.settings;
        self.apply_quality();
        let began = std::time::Instant::now();
        let event = self.event();
        let track = Track::of(event);
        let scenery = Scenery::generate(&track);
        let world = World::build(&track, &scenery, quality);
        let field = event.course.goes_round().then(|| Field::line_up(&track));
        let (grid, side) = field.as_ref().map_or((track.start, 0.0), |field| {
            grid_place(&track, field.rivals.len())
        });
        let start = self.switches.start_at.unwrap_or(grid);
        let mut car = Car::on_road(model.spec(), &track, start);
        car.move_aside(&track, side);
        let view = CarView::build(model, season, quality);
        let trails = Trails::new(season, quality);
        self.base_mut().add_child(&trails.root);
        self.base_mut().add_child(&world.root);
        self.base_mut().add_child(view.debris());
        self.base_mut().add_child(&view.root);

        let ghost = records::ghost(event, model)
            .filter(|_| field.is_none())
            .map(|ghost| GhostView::build(ghost, &model.shape(), &car));
        if let Some(ghost) = &ghost {
            self.base_mut().add_child(&ghost.root);
        }
        let field = field.map(|field| {
            let views = RivalViews::build(&field, season);
            self.base_mut().add_child(&views.root);
            (field, views)
        });

        self.rig.heading = car.forward();
        self.stage = Some(Stage {
            best: records::best(event, model),
            progress: start,
            last_car: car.clone(),
            track,
            scenery,
            world,
            car,
            view,
            trails,
            ghost,
            place: field
                .as_ref()
                .map_or(1, |(field, _)| field.rivals.len() + 1),
            field,
            start: (start, side),
            recording: Ghost::default(),
            time: 0.0,
            dead_for: 0.0,
            splits: Times::default(),
            split_shown: None,
            stuck_for: 0.0,
        });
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
        let track = &stage.track;
        let (start, side) = stage.start;
        let up = Vec3::Y * 2.0;
        // From where to where to look, for each kind of thing.
        let behind = |s: f32| (track.at(s - 7.0).pos + up, track.at(s + 6.0).pos);
        let mut views = vec![behind(start), behind(track.finish - 15.0)];
        if let Some(sign) = stage.scenery.signs.first() {
            let front = Vec3::new(sign.turn.sin(), 0.0, sign.turn.cos());
            views.push((sign.pos + front * 9.0 + up, sign.pos));
        }
        if let Some(lake) = track.lake {
            let centre = Vec3::new(lake.centre.x, lake.level, lake.centre.y);
            let nearest = track
                .points
                .iter()
                .min_by(|a, b| {
                    let away = |p: Vec3| p.distance_squared(centre);
                    away(a.pos).total_cmp(&away(b.pos))
                })
                .map_or(centre, |p| p.pos);
            views.push((nearest + up, centre));
        }
        if self.lookout.careful() {
            views.clear();
        }
        let Some((eye, target)) = views.get(frame / FRAMES_EACH).copied() else {
            stage.car.place(track, start);
            stage.car.move_aside(track, side);
            stage.last_car = stage.car.clone();
            stage.trails.clear();
            stage.view.rehearse(false);
            self.begin();
            return;
        };
        // Creeping along leaves tyre tracks to draw. They need the step, which
        // is what puts the wheels on the ground.
        let still = Controls::default();
        stage.car.place(track, start + frame as f32 * 0.6);
        for _ in 0..12 {
            stage
                .car
                .step(&still, track, &stage.scenery, &mut Vec::new());
        }
        stage.last_car = stage.car.clone();
        stage.view.update(
            &stage.car,
            &stage.car,
            0.0,
            &stage.track,
            still.throttle,
            false,
            DT,
        );
        stage.view.mute();
        stage.view.rehearse(true);
        stage.trails.update(&stage.car, &stage.track);
        if let Some(ghost) = &mut stage.ghost {
            ghost.rehearse(&stage.car);
        }
        if let Some((field, rivals)) = &mut stage.field {
            rivals.update(field, 1.0);
        }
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
            let best = best.map_or(String::new(), |t| format!("   Best {}", format_time(t)));
            let details = format!("{}{best}", self.name());
            let crash = self.lookout.report();
            self.lookout.step("showing the menu");
            self.menu().open(Occasion::Title, "", &details);
            if let Some(crash) = crash {
                self.menu().tell_of_crash(crash);
            }
        } else {
            self.line_up();
        }
    }

    fn name(&self) -> String {
        let kind = match self.settings.course {
            Course::Stage => "Stage",
            Course::Circuit => "Circuit",
            Course::Offroad => "Off-road",
        };
        format!("{kind} {}", self.seed)
    }

    /// Puts the car on the start line, with the clock about to run.
    fn line_up(&mut self) {
        self.lookout.step("driving");
        self.hud.set_visible(true);
        if let Some(blur) = &mut self.blur {
            blur.cut();
        }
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
                    lane: 0.0,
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
        if let Some((field, _)) = &mut stage.field {
            let under_way = matches!(self.phase, Phase::Racing | Phase::Finished);
            field.step(
                &mut stage.car,
                stage.progress,
                under_way.then_some(stage.time),
                &stage.track,
                &stage.scenery,
                &mut impacts,
            );
        }

        for impact in &impacts {
            stage.view.take_hit(impact, &stage.car);
            self.rig.shake = self.rig.shake.max(impact.severity().sqrt() * 0.5);
            match impact.struck {
                ObstacleKind::Solid => {}
                ObstacleKind::Sign(index) => {
                    let sign = stage.world.signs[index].clone();
                    let velocity = stage.car.vel * 0.8 + Vec3::Y * 4.0;
                    stage.view.throw(sign.upcast(), Vec3::Y * 0.9, velocity);
                }
                ObstacleKind::Bush(index) => stage.world.shrubs.flatten(index),
            }
        }
        if !racing {
            return;
        }

        stage.recording.record(stage.time, &stage.car);
        stage.time += DT;
        if stage.car.damage.engine_dead() {
            stage.dead_for += DT;
            if stage.dead_for > 2.5 {
                self.phase = Phase::Finished;
                self.open_menu(Occasion::Over, "Engine failed", "Out of the race");
                return;
            }
        }
        let car = &stage.car;
        let place = stage
            .track
            .locate(car.pos.x, car.pos.z)
            .map(|(s, side)| (stage.track.carry_on(stage.progress, s), side));
        let on_course = place.is_some_and(|(_, side)| side.abs() < 18.0) && car.up().y > 0.25;
        // Playing on the ice is fine; driving into the water is not.
        let on_lake = stage
            .track
            .lake
            .is_some_and(|lake| lake.outside(car.pos.x, car.pos.z) < 0.0);
        let (sunk, on_ice) = match self.settings.season {
            Season::Spring | Season::Summer | Season::Autumn => {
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

        if let Some((field, _)) = &stage.field {
            stage.place = field.place(stage.progress);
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
        let place = stage
            .field
            .as_ref()
            .map(|(field, _)| (stage.place, field.rivals.len() + 1));
        godot_print!("{} finished in {}", self.name(), format_time(time));
        let details = match best {
            Some(best) if time >= best => {
                format!("Best {}   +{:.1} s", format_time(best), time - best)
            }
            Some(best) => format!("New best, by {:.1} s", best - time),
            None => "First time here".into(),
        };
        if best.is_none_or(|best| time < best) && !self.switches.demo {
            records::save(
                self.event(),
                self.settings.car,
                &stage.splits,
                &stage.recording,
            );
        }
        let time = format_time(time);
        let (title, details) = match place {
            Some((place, cars)) => (
                format!("{} of {cars}", ordinal(place)),
                format!("{time}   {details}"),
            ),
            None => (format!("Finish {time}"), details),
        };
        self.open_menu(Occasion::Over, &title, &details);
    }

    fn put_back_on_road(&mut self) {
        if let Some(stage) = &mut self.stage {
            stage.car.place(&stage.track, stage.progress);
            stage.last_car = stage.car.clone();
            stage.stuck_for = 0.0;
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
                stage.view.mute();
                if let Some((_, rivals)) = &mut stage.field {
                    rivals.mute();
                }
            }
            let title = self.name();
            let details = format!(
                "Paused   {:.0} fps at {:.0}% resolution",
                self.pace.fps,
                self.render_scale() * 100.0
            );
            self.open_menu(Occasion::Paused, &title, &details);
        } else {
            self.menu().close();
        }
    }

    fn open_menu(&mut self, occasion: Occasion, title: &str, details: &str) {
        self.input.let_go_of_all();
        self.menu().open(occasion, title, details);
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
            // Vulkan forbid, and drivers may crash on. Phones smooth the
            // finished picture instead.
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
        if let Some((field, rivals)) = &mut stage.field {
            rivals.update(field, blend);
        }
        if let Some(ghost) = &mut stage.ghost {
            let shown = matches!(self.phase, Phase::Countdown(_) | Phase::Racing);
            let since = if self.phase == Phase::Racing {
                self.unspent
            } else {
                0.0
            };
            ghost.update(stage.time + since, shown);
        }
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
        self.input.arrange(size, inset);
        let menu_open = self.menu().is_open();
        let Some(stage) = &mut self.stage else {
            return;
        };
        if stage
            .split_shown
            .is_some_and(|(_, until)| stage.time > until)
        {
            stage.split_shown = None;
        }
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
                lap: (stage.splits.0.len() as u32 + 1).min(LAPS),
                rivals: field.rivals.iter().map(|r| r.progress).collect(),
            }),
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
