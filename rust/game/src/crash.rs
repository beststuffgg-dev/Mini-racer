//! Notices that the game crashed while starting, so that it can go easier on
//! the device the next time and say what happened.

use godot::classes::{ConfigFile, Engine, Os, ProjectSettings};
use godot::obj::Singleton;
use godot::prelude::*;

const FILE: &str = "user://starting.cfg";
const READING: &str = "reading the crash report";
/// Seconds of running well after which a start counts as a success.
const SAFE_AFTER: f32 = 20.0;
/// How often one version may crash before preparing the graphics is skipped.
const LAST_STRAW: i64 = 2;

pub struct Lookout {
    /// Crashes of this version so far.
    crashes: i64,
    /// What the last run was doing when it crashed.
    pub crashed_while: Option<String>,
    /// This version has not run before.
    first_run: bool,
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
        Lookout {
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
    pub fn report(&mut self) -> Option<String> {
        let step = self.crashed_while.take();
        if step.is_none() && !std::mem::take(&mut self.first_run) {
            return None;
        }
        self.first_run = false;
        self.step(READING);
        // Unless that is what went wrong.
        let android = if step.as_deref() == Some(READING) {
            None
        } else {
            android_report()
        };
        let Some(step) = step else {
            // Android remembers what happened to the version before this one.
            return android.map(|report| format!("Before this update it crashed: {report}."));
        };
        let android = android.map_or(String::new(), |report| format!(" ({report})"));
        Some(format!(
            "It crashed last time while {step}{android}. Graphics are now set to low."
        ))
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

/// What Android noted down about how the game last ended.
fn android_report() -> Option<String> {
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
    let (mut end, reason) = (0..count).find_map(|i| {
        let mut end = ask(&mut ends, "get", &[i.to_variant()])?;
        let reason = match number(&mut end, "getReason")? {
            3 => "out of memory",
            4 => "Java crash",
            5 => "native crash",
            6 => "not responding",
            _ => return None,
        };
        Some((end, reason))
    })?;
    let status = number(&mut end, "getStatus")?;
    let memory = number(&mut end, "getPss")? / 1024;
    let place = ask(&mut end, "getTraceInputStream", &[])
        .and_then(|mut trace| trace.try_call("readAllBytes", &[]).ok())
        .and_then(|bytes| bytes.try_to::<PackedByteArray>().ok())
        .map_or(String::new(), |bytes| libraries(bytes.as_slice()));
    Some(format!("{reason} {status}, {memory} MB{place}"))
}

fn ask(object: &mut Gd<Object>, method: &str, args: &[Variant]) -> Option<Gd<Object>> {
    object.try_call(method, args).ok()?.try_to().ok()
}

fn number(object: &mut Gd<Object>, method: &str) -> Option<i64> {
    object.try_call(method, &[]).ok()?.try_to().ok()
}

/// The first few libraries named in a crash record, which start with where it
/// happened. The record is binary, with readable names in it.
fn libraries(record: &[u8]) -> String {
    let mut found: Vec<String> = Vec::new();
    for word in record.split(|b| !b.is_ascii_graphic()) {
        let word = String::from_utf8_lossy(word);
        let Some(end) = word.find(".so") else {
            continue;
        };
        let name = word[..end]
            .rsplit('/')
            .next()
            .unwrap_or_default()
            .to_string();
        if !name.is_empty() && !found.contains(&name) {
            found.push(name);
        }
        if found.len() == 4 {
            break;
        }
    }
    if found.is_empty() {
        return String::new();
    }
    format!(", in {}", found.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_library_names_in_a_binary_record() {
        let record = b"\x0a\x12/vendor/lib64/hw/vulkan.powervr.so\x00\x01\x02/system/lib64/libc.so\x08\xff/vendor/lib64/hw/vulkan.powervr.so\x00";
        assert_eq!(libraries(record), ", in vulkan.powervr, libc");
        assert_eq!(libraries(b"\x00\xffnothing"), "");
    }
}
