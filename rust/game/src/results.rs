//! What the finish screen says about a drive.

use racer_core::track::Course;

use crate::records::{Times, format_time};
use crate::stage::Stage;

/// One line of a table.
pub struct Line {
    pub cells: [String; 3],
    /// The one to look at.
    pub stands_out: bool,
}

pub struct Results {
    pub title: String,
    pub summary: String,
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
            parts: Vec::new(),
            order: Vec::new(),
        }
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
        let (title, summary) = match &order {
            Some(order) => {
                let place = format!("{} of {}", ordinal(stage.place), order.len());
                (place, format!("{time}. {compared}"))
            }
            None => (format!("Finish {time}"), compared),
        };
        Results {
            title,
            summary,
            parts: parts(stage.event.course, &stage.splits, &stage.best),
            order: order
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
        }
    }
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

fn ordinal(place: usize) -> String {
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
