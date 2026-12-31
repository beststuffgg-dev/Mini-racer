//! Notices that the game crashed while starting, so that it can go easier on
//! the device the next time and say what happened.

use godot::classes::{ConfigFile, Engine, Os, ProjectSettings, RenderingServer, Time};
use godot::obj::Singleton;
use godot::prelude::*;
use racer_core::tombstone;

const FILE: &str = "user://starting.cfg";
/// Reports get long.
const MOST_CRASHES: usize = 3;
const READING: &str = "reading the crash report";
/// Seconds of running well after which a start counts as a success.
const SAFE_AFTER: f32 = 20.0;
/// How often one version may crash before preparing the graphics is skipped.
const LAST_STRAW: i64 = 2;

/// What to tell the player about a crash.
pub struct Report {
    pub message: String,
    /// Android's own record, for whoever is going to fix it.
    pub android: Option<String>,
}

pub struct Lookout {
    /// Crashes of this version so far.
    crashes: i64,
    /// What the last run was doing when it crashed.
    pub crashed_while: Option<String>,
    /// This version has not run before.
    first_run: bool,
    /// When the last crash that the player was told of happened, in seconds
    /// since 1970.
    told: i64,
    /// Counts down while there is something to look out for.
    left: Option<f32>,
}

impl Lookout {
    pub fn new() -> Lookout {
        let mut file = ConfigFile::new_gd();
        // A missing file just means that nothing ever went wrong.
        let _ = file.load(FILE);
        let text = |key: &str| {
            file.get_value_ex("start", key)
                .default(&"".to_variant())
                .done()
                .to_string()
        };
        let step = Some(text("step")).filter(|step| !step.is_empty());
        let first_run = text("version") != version();
        let before = if first_run {
            0
        } else {
            text("crashes").parse().unwrap_or(0)
        };
        // Without a note of it, crashes from long ago are not worth telling.
        let yesterday = Time::singleton().get_unix_time_from_system() as i64 - 24 * 3600;
        Lookout {
            told: text("told").parse().unwrap_or(yesterday),
            crashes: before + i64::from(step.is_some()),
            crashed_while: step,
            first_run,
            left: None,
        }
    }

    /// Whether to draw as little as possible behind the loading screen.
    pub fn careful(&self) -> bool {
        self.crashes >= LAST_STRAW
    }

    /// Tells the player about a crash, once, if there was one.
    pub fn report(&mut self) -> Option<Report> {
        let step = self.crashed_while.take();
        if step.is_none() && !std::mem::take(&mut self.first_run) {
            return None;
        }
        self.first_run = false;
        self.step(READING);
        let told = self.told;
        // Unless that is what went wrong.
        let android = if step.as_deref() == Some(READING) {
            None
        } else {
            android_report(told)
        };
        self.told = Time::singleton().get_unix_time_from_system() as i64;
        let low = if self.careful() {
            " Graphics are set to low."
        } else {
            ""
        };
        let message = match step {
            Some(step) => format!("It crashed last time while {step}.{low}"),
            // Android remembers what happened to the version before this one.
            None if android.is_some() => "It crashed before this update.".into(),
            None => return None,
        };
        Some(Report { message, android })
    }

    /// Writes down what is about to be done, in case it is the last thing.
    pub fn step(&mut self, what: &str) {
        self.left = Some(SAFE_AFTER);
        self.write(what);
    }

    /// Call once per frame.
    pub fn watch(&mut self, delta: f32) {
        if let Some(left) = &mut self.left {
            *left -= delta;
            if *left <= 0.0 {
                self.all_well();
            }
        }
    }

    /// The game runs, or is being left on purpose.
    pub fn all_well(&mut self) {
        if self.left.take().is_some() {
            self.write("");
        }
    }

    fn write(&self, step: &str) {
        let mut file = ConfigFile::new_gd();
        for (key, value) in [
            ("version", version()),
            ("crashes", self.crashes.to_string()),
            ("told", self.told.to_string()),
            ("step", step.to_string()),
        ] {
            file.set_value("start", key, &value.to_variant());
        }
        let _ = file.save(FILE);
    }
}

fn version() -> String {
    ProjectSettings::singleton()
        .get_setting("application/config/version")
        .to_string()
}

/// What Android noted down about crashes after a time.
fn android_report(after: i64) -> Option<String> {
    if !Os::singleton().has_feature("android") {
        return None;
    }
    let mut runtime = Engine::singleton().get_singleton("AndroidRuntime")?;
    let mut activity = ask(&mut runtime, "getActivity", &[])?;
    let package = activity.try_call("getPackageName", &[]).ok()?;
    let mut manager = ask(
        &mut activity,
        "getSystemService",
        &["activity".to_variant()],
    )?;
    let mut ends = ask(
        &mut manager,
        "getHistoricalProcessExitReasons",
        &[package, 0.to_variant(), 8.to_variant()],
    )?;
    // Newest first. Most are nothing to worry about, such as being closed.
    let count = ends.try_call("size", &[]).ok()?.try_to::<i64>().ok()?;
    let crashes: Vec<String> = (0..count)
        .filter_map(|i| describe_end(&mut ask(&mut ends, "get", &[i.to_variant()])?, after))
        .take(MOST_CRASHES)
        .collect();
    if crashes.is_empty() {
        return None;
    }
    let graphics = RenderingServer::singleton();
    Some(format!(
        "Roadway Racer {}, {} {}\n\n{}",
        version(),
        graphics.get_video_adapter_name(),
        graphics.get_video_adapter_api_version(),
        crashes.join("\n")
    ))
}

/// `None` if the game did not crash that time, or not after the given one.
fn describe_end(end: &mut Gd<Object>, after: i64) -> Option<String> {
    const NATIVE: i64 = 5;
    let reason = number(end, "getReason")?;
    let name = match reason {
        3 => "Out of memory",
        4 => "Java crash",
        NATIVE => "Native crash",
        6 => "Not responding",
        _ => return None,
    };
    let status = number(end, "getStatus").unwrap_or(0);
    let when = number(end, "getTimestamp").unwrap_or(0) / 1000;
    if when <= after {
        return None;
    }
    let record = ask(end, "getTraceInputStream", &[])
        .and_then(|mut trace| trace.try_call("readAllBytes", &[]).ok())
        .and_then(|bytes| bytes.try_to::<PackedByteArray>().ok())
        .unwrap_or_default();
    let details = if reason == NATIVE {
        tombstone::describe(record.as_slice())
    } else {
        String::from_utf8_lossy(record.as_slice())
            .chars()
            .take(4000)
            .collect()
    };
    Some(format!("{name} {status} at {when}\n{details}"))
}

fn ask(object: &mut Gd<Object>, method: &str, args: &[Variant]) -> Option<Gd<Object>> {
    object.try_call(method, args).ok()?.try_to().ok()
}

fn number(object: &mut Gd<Object>, method: &str) -> Option<i64> {
    object.try_call(method, &[]).ok()?.try_to().ok()
}
