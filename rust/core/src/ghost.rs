//! A recorded drive, to race against later.

use glam::{Quat, Vec3};

use crate::vehicle::Car;

/// Seconds between recorded poses. The ones in between are worked out.
const INTERVAL: f32 = 0.1;
/// First bytes of a saved ghost; the last one is the format's number.
const MARK: [u8; 4] = *b"MRG\x01";
const POSE_BYTES: usize = 3 * 4 + 4 * 2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub pos: Vec3,
    pub rot: Quat,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ghost {
    poses: Vec<Pose>,
}

impl Ghost {
    /// Call at every step of the drive, with the time since the start.
    pub fn record(&mut self, time: f32, car: &Car) {
        if time >= self.poses.len() as f32 * INTERVAL {
            self.poses.push(Pose {
                pos: car.pos,
                rot: car.rot,
            });
        }
    }

    pub fn is_empty(&self) -> bool {
        self.poses.is_empty()
    }

    /// Where the car was at `time`. It waits at both ends of the drive.
    pub fn at(&self, time: f32) -> Option<Pose> {
        let last = self.poses.len().checked_sub(1)?;
        let x = (time / INTERVAL).clamp(0.0, last as f32);
        let (i, t) = (x as usize, x.fract());
        let (a, b) = (self.poses[i], self.poses[(i + 1).min(last)]);
        Some(Pose {
            pos: a.pos.lerp(b.pos, t),
            rot: a.rot.slerp(b.rot, t),
        })
    }

    /// The same drive, taking `factor` times as long.
    pub fn stretched(&self, factor: f32) -> Ghost {
        let count = (self.poses.len() as f32 * factor).ceil() as usize;
        let poses = (0..count).filter_map(|i| self.at(i as f32 * INTERVAL / factor));
        Ghost {
            poses: poses.collect(),
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = MARK.to_vec();
        for pose in &self.poses {
            for v in pose.pos.to_array() {
                bytes.extend(v.to_le_bytes());
            }
            for v in pose.rot.to_array() {
                bytes.extend(((v * 32767.0).round() as i16).to_le_bytes());
            }
        }
        bytes
    }

    /// `None` for anything that is not a whole, sensible ghost.
    pub fn from_bytes(bytes: &[u8]) -> Option<Ghost> {
        let body = bytes.strip_prefix(&MARK)?;
        let (poses, rest) = body.as_chunks::<POSE_BYTES>();
        if !rest.is_empty() {
            return None;
        }
        let poses = poses
            .iter()
            .map(|bytes| {
                let (places, turns) = bytes.split_at(12);
                let mut places = places.as_chunks::<4>().0.iter();
                let mut turns = turns.as_chunks::<2>().0.iter();
                let pos = Vec3::from_array(
                    [(); 3].map(|()| places.next().map_or(0.0, |b| f32::from_le_bytes(*b))),
                );
                let rot = Quat::from_array([(); 4].map(|()| {
                    turns
                        .next()
                        .map_or(0.0, |b| f32::from(i16::from_le_bytes(*b)))
                }));
                (pos.is_finite() && rot.length_squared() > 0.0).then(|| Pose {
                    pos,
                    rot: rot.normalize(),
                })
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Ghost { poses })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drive() -> Ghost {
        Ghost {
            poses: (0..40)
                .map(|i| Pose {
                    pos: Vec3::new(i as f32 * 2.0, 1.0, -3.5),
                    rot: Quat::from_rotation_y(i as f32 * 0.05),
                })
                .collect(),
        }
    }

    #[test]
    fn moves_smoothly_and_waits_at_the_ends() {
        let ghost = drive();
        assert_eq!(ghost.at(-1.0).unwrap().pos.x, 0.0);
        assert!((ghost.at(0.25).unwrap().pos.x - 5.0).abs() < 1e-3);
        assert_eq!(ghost.at(99.0).unwrap().pos.x, 78.0);
        assert!(Ghost::default().at(1.0).is_none());
    }

    #[test]
    fn can_be_slowed_down() {
        let slow = drive().stretched(1.5);
        assert!((slow.at(1.5).unwrap().pos.x - 20.0).abs() < 1e-3);
        assert_eq!(slow.at(99.0).unwrap().pos.x, 78.0);
    }

    #[test]
    fn survives_saving_but_not_damage() {
        let ghost = drive();
        let bytes = ghost.to_bytes();
        let back = Ghost::from_bytes(&bytes).unwrap();
        for (a, b) in ghost.poses.iter().zip(&back.poses) {
            assert_eq!(a.pos, b.pos);
            assert!(a.rot.angle_between(b.rot) < 0.002);
        }
        assert!(Ghost::from_bytes(&bytes[..bytes.len() - 1]).is_none());
        assert!(Ghost::from_bytes(b"something else").is_none());
        assert!(Ghost::from_bytes(b"").is_none());
    }
}
