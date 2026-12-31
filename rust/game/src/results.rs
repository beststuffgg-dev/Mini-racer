//! What the finish screen says about a drive.

use racer_core::career::{Entry, Payout};
use racer_core::field::{NAMES, RIVALS};
use racer_core::stars::{MOST, Targets};
use racer_core::track::Course;

use crate::records::{Times, format_time};
use crate::settings::{setting, thousands};
use crate::stage::Stage;
use crate::stars::Row;

/// One line of a table.
pub struct Line {
    pub cells: [String; 3],
    /// The one to look at.
    pub stands_out: bool,
}

pub struct Results {
    pub title: String,
    pub summary: String,
    /// How many there are, and what it takes to get one more.
    pub stars: Option<Row>,
    /// What the race paid.
    pub earned: String,
    /// Each lap, or each third of a stage.
    pub parts: Vec<Line>,
    /// Everyone from first to last, if there were others.
    pub order: Vec<Line>,
}

impl Results {
    pub fn broken_down() -> Results {
        Results {
            title: "Engine failed".into(),
            summary: "Out of the race".into(),
            stars: None,
            earned: String::new(),
            parts: Vec::new(),
            order: Vec::new(),
        }
    }

    pub fn rate(&mut self, stars: usize, targets: &Targets) {
        let more = targets.time_for(stars + 1).map(|time| {
            let time = format_time(time);
            format!("{} stars: {time}", stars + 1)
        });
        self.stars = Some(Row {
            earned: stars,
            of: MOST,
            says: more.unwrap_or_default(),
        });
    }

    /// Adds what a race outside the career paid.
    pub fn pay_outside(&mut self, paid: u32, stars: usize, credits: u32) {
        let credits = thousands(credits);
        self.earned = format!("{}. You have {credits}.", prize(paid, stars));
    }

    /// Adds what a career event paid, and what that leaves.
    pub fn pay(&mut self, payout: Payout, credits: u32) {
        let mut earned = prize(payout.prize, payout.stars);
        if payout.repairs > 0 {
            earned += &format!(", repairs {}", thousands(payout.repairs));
        }
        earned += &format!(". You have {}.", thousands(credits));
        if !payout.opened.is_empty() {
            let named = |next: &Entry| setting(next.event());
            let opened: Vec<String> = payout.opened.iter().map(named).collect();
            earned += &format!("\nNow open: {}.", opened.join(" and "));
        }
        self.earned = earned;
    }

    /// Of a drive that has just reached the finish.
    pub fn of(stage: &Stage) -> Results {
        let time = format_time(stage.time);
        let compared = match stage.best.total() {
            Some(best) if stage.time >= best => {
                format!(
                    "Best {}, {:.1} s ahead",
                    format_time(best),
                    stage.time - best
                )
            }
            Some(best) => format!("New best, by {:.1} s", best - stage.time),
            None => "First time here".into(),
        };
        let order = stage.field.as_ref().map(|(field, _)| field.order());
        let times = stage.entry().and_then(Entry::times);
        let (title, summary) = match &order {
            Some(order) => {
                let place = format!("{} of {}", ordinal(stage.place), order.len());
                (place, format!("{time}. {compared}"))
            }
            None if times.is_some() => {
                let place = format!("{} of {}", ordinal(stage.final_place()), RIVALS + 1);
                (place, format!("{time}. {compared}"))
            }
            None => (format!("Finish {time}"), compared),
        };
        Results {
            title,
            summary,
            stars: None,
            earned: String::new(),
            parts: parts(stage.event.course, &stage.splits, &stage.best),
            order: match times {
                Some(times) => rally_order(stage.time, times),
                None => order
                    .into_iter()
                    .flatten()
                    .enumerate()
                    .map(|(i, rival)| {
                        let (name, result) = match rival {
                            None => ("You", time.clone()),
                            Some(rival) => {
                                let behind = stage.progress - rival.progress;
                                let result = rival.finished.map_or_else(
                                    || format!("{:.0} m behind", behind.max(0.0)),
                                    format_time,
                                );
                                (rival.name, result)
                            }
                        };
                        Line {
                            cells: [(i + 1).to_string(), name.into(), result],
                            stands_out: rival.is_none(),
                        }
                    })
                    .collect(),
            },
        }
    }
}

fn prize(prize: u32, stars: usize) -> String {
    let ending = if stars == 1 { "" } else { "s" };
    format!("Prize {} for {stars} star{ending}", thousands(prize))
}

/// Everyone's times on a rally stage, quickest first.
fn rally_order(time: f32, others: [f32; RIVALS]) -> Vec<Line> {
    let mut all: Vec<_> = NAMES.into_iter().zip(others).collect();
    let place = others.iter().filter(|other| **other < time).count();
    all.insert(place, ("You", time));
    let line = |(i, (name, time)): (usize, (&str, f32))| Line {
        cells: [(i + 1).to_string(), name.into(), format_time(time)],
        stands_out: i == place,
    };
    all.into_iter().enumerate().map(line).collect()
}

/// How long each part took, and how that compares to the best drive.
fn parts(course: Course, times: &Times, best: &Times) -> Vec<Line> {
    let kind = if course.goes_round() { "Lap" } else { "Part" };
    let took = times.parts();
    let before = best.parts();
    let quickest = took.iter().copied().fold(f32::MAX, f32::min);
    took.iter()
        .enumerate()
        .map(|(i, took)| {
            let compared = before
                .get(i)
                .map_or(String::new(), |before| format!("{:+.1}", took - before));
            Line {
                cells: [format!("{kind} {}", i + 1), format_time(*took), compared],
                // Parts of a stage are not alike, so none is the quickest.
                stands_out: course.goes_round() && *took == quickest,
            }
        })
        .collect()
}

pub fn ordinal(place: usize) -> String {
    let ending = match place {
        1 => "st",
        2 => "nd",
        3 => "rd",
        _ => "th",
    };
    format!("{place}{ending}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_each_lap_to_the_best_drive() {
        let now = Times(vec![40.0, 75.0, 111.0]);
        let best = Times(vec![39.0, 77.0, 113.0]);
        let lines = parts(Course::Circuit, &now, &best);
        assert_eq!(lines[0].cells, ["Lap 1", "0:40.0", "+1.0"]);
        assert_eq!(lines[1].cells, ["Lap 2", "0:35.0", "-3.0"]);
        let outstanding: Vec<bool> = lines.iter().map(|line| line.stands_out).collect();
        assert_eq!(outstanding, [false, true, false]);
        assert_eq!(
            parts(Course::Stage, &now, &Times::default())[2].cells[2],
            ""
        );
    }
}
