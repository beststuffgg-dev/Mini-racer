//! Car physics: a rigid body on four sprung wheels.
//!
//! Arcade with depth. Tyres, weight transfer and surfaces are modelled, then a
//! few driver aids (automatic counter-steer, anti-lock brakes, yaw damping)
//! keep it controllable with on-screen buttons.

use glam::{Mat3, Quat, Vec2, Vec3, Vec3Swizzles};

use crate::drag::Gearbox;
use crate::ground::{KINDS, Surface};
use crate::scenery::{ObstacleKind, Scenery};
use crate::track::Track;
use crate::{lerp, smoothstep};

/// Physics steps per second.
pub const RATE: f32 = 120.0;
pub const DT: f32 = 1.0 / RATE;

const GRAVITY: f32 = 9.81;
/// Slower than this, slip is measured as if moving at this speed, so a parked
/// car stays calm.
const SLIP_SPEED_FLOOR: f32 = 3.0;
/// Hits slower than this do no damage.
const DAMAGE_SPEED: f32 = 3.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct Controls {
    /// -1 is full left, 1 is full right.
    pub steer: f32,
    pub throttle: f32,
    /// Also reverses once the car has stopped.
    pub brake: f32,
    pub handbrake: bool,
    /// Asks for the next gear, in a car with a gear lever.
    pub shift: bool,
}

#[derive(Clone, Debug)]
pub struct CarSpec {
    pub mass: f32,
    /// Resistance to pitching, yawing and rolling.
    pub inertia: Vec3,
    /// Centre of mass above the ground at rest.
    pub com_height: f32,
    pub half_track: f32,
    /// Distance of the front and rear axles from the centre of mass.
    pub front_axle: f32,
    pub rear_axle: f32,
    pub wheel_radius: f32,
    /// Wheel travel from fully extended to the bump stop.
    pub travel: f32,
    pub spring: f32,
    pub damping: f32,
    pub anti_roll: f32,
    /// Torque at 1000, 2000, ... rpm.
    pub torque: [f32; 8],
    pub redline: f32,
    pub gears: [f32; 6],
    pub reverse: f32,
    /// Seconds without drive while it changes up.
    pub shift_time: f32,
    pub final_drive: f32,
    /// Share of drive sent to the front wheels.
    pub front_drive: f32,
    /// How firmly the front and rear axles are tied together.
    pub axle_lock: f32,
    /// How much wheelspin the car allows; 1 is tidy.
    pub wheelspin: f32,
    pub brake_torque: f32,
    pub brake_front: f32,
    pub drag: f32,
    pub downforce: f32,
    pub grip: f32,
    /// Body box, for hits.
    pub half_size: Vec3,
    /// How firmly the wheels of one axle are tied together.
    pub diff_lock: f32,
    /// How far the engine's pull goes to the wheel of an axle that carries
    /// more, 0 to 1, instead of half to each.
    pub bias: f32,
    /// Share of the engine's pull that a turbo adds once it spins.
    pub turbo: f32,
    /// How well its tyres hold on each kind of ground; 1 is the usual.
    pub tyres: [f32; KINDS],
    /// Divides the harm done by crashes.
    pub toughness: f32,
}

impl CarSpec {
    /// The milestone 1 car: a four-wheel-drive rally hatchback.
    pub fn rally_hatch() -> Self {
        Self {
            mass: 1240.0,
            inertia: Vec3::new(1750.0, 1450.0, 560.0),
            com_height: 0.5,
            half_track: 0.79,
            front_axle: 1.24,
            rear_axle: 1.3,
            wheel_radius: 0.325,
            travel: 0.26,
            spring: 40_000.0,
            damping: 3_600.0,
            anti_roll: 9_000.0,
            torque: [190.0, 280.0, 390.0, 425.0, 420.0, 385.0, 320.0, 200.0],
            redline: 7200.0,
            gears: [3.3, 2.3, 1.72, 1.34, 1.08, 0.88],
            reverse: 3.2,
            shift_time: 0.14,
            final_drive: 4.1,
            front_drive: 0.45,
            axle_lock: 18.0,
            wheelspin: 1.0,
            brake_torque: 6200.0,
            brake_front: 0.6,
            drag: 0.62,
            downforce: 0.9,
            grip: 1.5,
            half_size: Vec3::new(0.88, 0.62, 2.0),
            diff_lock: 60.0,
            bias: 0.0,
            turbo: 0.0,
            tyres: [1.0; KINDS],
            toughness: 1.0,
        }
    }

    /// Heavy, soft and rear-wheel drive, with a big engine: slower into a
    /// corner than the hatchback, and out of it sideways.
    pub fn muscle_coupe() -> Self {
        Self {
            mass: 1520.0,
            inertia: Vec3::new(2350.0, 2050.0, 650.0),
            com_height: 0.5,
            half_track: 0.8,
            front_axle: 1.32,
            rear_axle: 1.46,
            wheel_radius: 0.34,
            travel: 0.25,
            spring: 40_000.0,
            damping: 3_500.0,
            anti_roll: 6_000.0,
            torque: [390.0, 500.0, 560.0, 570.0, 530.0, 430.0, 280.0, 120.0],
            redline: 5900.0,
            gears: [2.9, 2.0, 1.5, 1.18, 0.96, 0.8],
            reverse: 2.9,
            shift_time: 0.14,
            final_drive: 3.7,
            front_drive: 0.0,
            axle_lock: 0.0,
            wheelspin: 2.4,
            brake_torque: 6600.0,
            brake_front: 0.62,
            drag: 0.66,
            downforce: 0.3,
            grip: 1.36,
            half_size: Vec3::new(0.92, 0.6, 2.32),
            diff_lock: 60.0,
            bias: 0.0,
            turbo: 0.0,
            tyres: [1.0; KINDS],
            toughness: 1.0,
        }
    }

    /// The most power the engine makes, in horsepower.
    pub fn horsepower(&self) -> f32 {
        let watts = |(i, torque): (usize, &f32)| {
            torque * (1000.0 * (i + 1) as f32).min(self.redline) * std::f32::consts::TAU / 60.0
        };
        self.torque
            .iter()
            .enumerate()
            .map(watts)
            .fold(0.0, f32::max)
            / 745.7
    }

    /// The most the engine can push the car with at a speed, in newtons.
    pub fn pull_at(&self, speed: f32) -> f32 {
        let pull = |gear: &f32| {
            let ratio = gear * self.final_drive;
            let rpm = speed / self.wheel_radius * ratio * 60.0 / std::f32::consts::TAU;
            if rpm > self.redline {
                return 0.0;
            }
            let blown = 1.0 + self.turbo * smoothstep(0.3, 0.55, rpm / self.redline);
            self.torque_at(rpm.max(3000.0)) * blown * ratio / self.wheel_radius
        };
        self.gears.iter().map(pull).fold(0.0, f32::max)
    }

    fn torque_at(&self, rpm: f32) -> f32 {
        let x = (rpm / 1000.0 - 1.0).clamp(0.0, 7.0);
        let i = (x as usize).min(6);
        lerp(self.torque[i], self.torque[i + 1], x - i as f32)
    }

    /// Spring length with the wheel hanging free, chosen so that the car rests
    /// at `com_height`.
    fn rest_length(&self) -> f32 {
        self.mass * GRAVITY / 4.0 / self.spring + self.travel * 0.6
    }

    /// Where the top of each suspension strut meets the body, relative to the
    /// centre of mass. Order: front left, front right, rear left, rear right.
    fn strut(&self, wheel: usize) -> Vec3 {
        let x = if wheel.is_multiple_of(2) {
            -self.half_track
        } else {
            self.half_track
        };
        let z = if wheel < 2 {
            -self.front_axle
        } else {
            self.rear_axle
        };
        let y = self.wheel_radius - self.com_height + self.travel * 0.6;
        Vec3::new(x, y, z)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Wheel {
    /// Current distance from strut top to wheel centre.
    pub length: f32,
    pub grounded: bool,
    /// Rotation speed; positive drives forwards.
    pub spin: f32,
    pub angle: f32,
    /// How hard the tyre is sliding: 1 is the limit of grip.
    pub slip: f32,
    pub contact: Vec3,
    pub surface: Surface,
    compression: f32,
}

/// Something hit the car.
#[derive(Clone, Copy, Debug)]
pub struct Impact {
    /// Relative to the centre of mass, in the car's own axes.
    pub local_point: Vec3,
    /// Direction the body is pushed, in the car's own axes.
    pub local_push: Vec3,
    /// Closing speed.
    pub speed: f32,
    pub struck: ObstacleKind,
}

impl Impact {
    /// 0 for a harmless touch, 1 for a wreck.
    pub fn severity(&self) -> f32 {
        ((self.speed - DAMAGE_SPEED) / 26.0).clamp(0.0, 1.0)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Damage {
    /// 0 is fine, 1 is dead.
    pub engine: f32,
    /// Bent suspension and torn tyres, 0 to 1, in the usual wheel order.
    pub wheels: [f32; 4],
}

impl Damage {
    /// Records a hit at a point relative to the centre of mass. Harm grows
    /// with the energy of the crash, so a knock at walking pace does nothing.
    pub fn add(&mut self, point: Vec3, speed: f32, spec: &CarSpec) {
        let half_size = spec.half_size;
        let harm = 0.4 * ((speed - 4.0).max(0.0) / 30.0).powi(2) / spec.toughness;
        let along = point.z / half_size.z;
        self.engine = (self.engine + harm * smoothstep(0.2, 1.0, -along)).min(1.0);
        for (i, wheel) in self.wheels.iter_mut().enumerate() {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let end = if i < 2 { -0.7 } else { 0.7 };
            let near = smoothstep(-0.3, 0.8, point.x / half_size.x * side)
                * smoothstep(0.9, 0.2, (along - end).abs());
            *wheel = (*wheel + harm * 1.2 * near).min(1.0);
        }
    }

    pub fn engine_dead(&self) -> bool {
        self.engine >= 1.0
    }

    /// Constant steering pull towards the worse front wheel.
    fn pull(&self) -> f32 {
        0.05 * (self.wheels[1] - self.wheels[0])
    }
}

#[derive(Clone, Debug)]
pub struct Car {
    pub spec: CarSpec,
    /// Centre of mass.
    pub pos: Vec3,
    pub rot: Quat,
    pub vel: Vec3,
    /// Angular velocity in world axes.
    pub ang: Vec3,
    pub wheels: [Wheel; 4],
    /// -1 is reverse; 1 to 6 are forward gears.
    pub gear: i32,
    pub rpm: f32,
    pub steer_angle: f32,
    pub damage: Damage,
    /// Set when the driver changes gear, rather than the car.
    pub gearbox: Option<Gearbox>,
    shift_timer: f32,
    /// How fast the turbo spins, 0 to 1.
    boost: f32,
    /// Runs from 0 to 1 over and over; a hurt engine misses its start.
    misfire: f32,
    /// Signs knocked over and bushes flattened, which are no longer in the way.
    broken: Vec<ObstacleKind>,
}

impl Car {
    /// A car standing on the road at distance `s`.
    pub fn on_road(spec: CarSpec, track: &Track, s: f32) -> Self {
        let wheel = Wheel {
            length: spec.travel * 0.6,
            grounded: true,
            spin: 0.0,
            angle: 0.0,
            slip: 0.0,
            contact: Vec3::ZERO,
            surface: crate::ground::GRAVEL,
            compression: 0.0,
        };
        let mut car = Self {
            spec,
            pos: Vec3::ZERO,
            rot: Quat::IDENTITY,
            vel: Vec3::ZERO,
            ang: Vec3::ZERO,
            wheels: [wheel; 4],
            gear: 1,
            rpm: 1000.0,
            steer_angle: 0.0,
            damage: Damage::default(),
            gearbox: None,
            misfire: 0.0,
            shift_timer: 0.0,
            boost: 0.0,
            broken: Vec::new(),
        };
        car.place(track, s);
        car
    }

    /// Puts the car back on the road, stopped. Damage stays.
    pub fn place(&mut self, track: &Track, s: f32) {
        let point = track.at(s);
        let up = track.normal(point.pos.x, point.pos.z);
        let forward = point.forward();
        let forward = (forward - up * forward.dot(up)).normalize();
        self.rot = Quat::from_mat3(&Mat3::from_cols(forward.cross(up), up, -forward));
        self.pos = point.pos + up * (self.spec.com_height + 0.03);
        self.vel = Vec3::ZERO;
        self.ang = Vec3::ZERO;
        self.gear = 1;
        self.steer_angle = 0.0;
        self.shift_timer = 0.0;
        self.gearbox = self.gearbox.as_ref().map(|_| Gearbox::default());
        for wheel in &mut self.wheels {
            wheel.spin = 0.0;
        }
    }

    /// Whether the engine is pulling, rather than broken or cutting out.
    pub fn engine_firing(&self) -> bool {
        let hurt = self.damage.engine;
        !self.damage.engine_dead() && self.misfire >= 0.6 * smoothstep(0.55, 1.0, hurt)
    }

    pub fn forward(&self) -> Vec3 {
        self.rot * Vec3::NEG_Z
    }

    pub fn up(&self) -> Vec3 {
        self.rot * Vec3::Y
    }

    /// Forward speed; negative when reversing.
    pub fn speed(&self) -> f32 {
        self.vel.dot(self.forward())
    }

    /// Wheel centre relative to the centre of mass, in the car's own axes.
    pub fn wheel_centre(&self, wheel: usize) -> Vec3 {
        self.spec.strut(wheel) - Vec3::Y * self.wheels[wheel].length
    }

    fn velocity_at(&self, offset: Vec3) -> Vec3 {
        self.vel + self.ang.cross(offset)
    }

    fn apply_inverse_inertia(&self, torque: Vec3) -> Vec3 {
        self.rot * ((self.rot.inverse() * torque) / self.spec.inertia)
    }

    fn push(&mut self, impulse: Vec3, offset: Vec3) {
        self.vel += impulse / self.spec.mass;
        self.ang += self.apply_inverse_inertia(offset.cross(impulse));
    }

    /// Pushes two cars apart where they touch. Gives back how fast they met
    /// and where that was, relative to the first car, with the push it got.
    pub fn collide(&mut self, other: &mut Car) -> Option<(f32, Vec3, Vec3)> {
        // Three upright cylinders stand in for each car.
        const SPOTS: [f32; 3] = [-1.3, 0.0, 1.3];
        const RADIUS: f32 = 0.88;
        let apart = other.pos - self.pos;
        if apart.length_squared() > 25.0 || apart.y.abs() > 1.4 {
            return None;
        }
        let spots = |car: &Car| SPOTS.map(|z| car.rot * Vec3::new(0.0, 0.0, z));
        let (mine, theirs) = (spots(self), spots(other));
        let (gap, a, b) = mine
            .iter()
            .flat_map(|a| theirs.iter().map(move |b| (*a, *b)))
            .map(|(a, b)| {
                let gap = (apart + b - a) * Vec3::new(1.0, 0.0, 1.0);
                (gap, a, b)
            })
            .min_by(|x, y| x.0.length_squared().total_cmp(&y.0.length_squared()))?;
        let depth = 2.0 * RADIUS - gap.length();
        if depth <= 0.0 {
            return None;
        }
        let normal = -gap.normalize_or(Vec3::X);
        // Level with the middle of each car, so a touch does not roll it.
        let level = Vec3::new(1.0, 0.0, 1.0);
        let (a, b) = (a * level - normal * RADIUS, b * level + normal * RADIUS);
        let closing = -(self.velocity_at(a) - other.velocity_at(b)).dot(normal);
        self.pos += normal * depth * 0.5;
        other.pos -= normal * depth * 0.5;
        if closing <= 0.0 {
            return None;
        }
        let ease = |car: &Car, offset: Vec3| {
            1.0 / car.spec.mass
                + car
                    .apply_inverse_inertia(offset.cross(normal))
                    .cross(offset)
                    .dot(normal)
        };
        let impulse = closing * 1.2 / (ease(self, a) + ease(other, b));
        self.push(normal * impulse, a);
        other.push(-normal * impulse, b);
        Some((closing, self.rot.inverse() * a, normal))
    }

    /// Advances by [`DT`]. Hits are added to `impacts`.
    pub fn step(
        &mut self,
        controls: &Controls,
        track: &Track,
        scenery: &Scenery,
        impacts: &mut Vec<Impact>,
    ) {
        let speed = self.speed();
        let reversing = self.choose_direction(controls, speed);
        let (throttle, brake) = if reversing {
            (controls.brake * 0.6, controls.throttle)
        } else {
            (controls.throttle, controls.brake)
        };
        // Hold still on slopes when the driver is not touching the pedals.
        let idle = throttle < 0.05 && speed.abs() < 0.8;
        let brake = if idle { brake.max(0.4) } else { brake };
        // The handbrake locks the rear wheels. Going straight, the others help
        // to stop; in a corner they roll on, so that the tail comes round.
        let helped = if controls.handbrake {
            0.55 * smoothstep(0.5, 0.15, controls.steer.abs())
        } else {
            0.0
        };
        let brake = brake.max(helped);

        self.steer(controls.steer, speed);
        self.suspend(track);
        let drive = self.run_engine(throttle, controls.handbrake, controls.shift);
        let force = self.drive_tyres(drive, brake, controls.handbrake);

        let mut total = force.0 - Vec3::Y * GRAVITY * self.spec.mass;
        total -= self.vel * self.vel.length() * self.spec.drag;
        if self.wheels.iter().any(|w| w.grounded) {
            total -= self.up() * self.spec.downforce * speed * speed;
        }
        self.vel += total / self.spec.mass * DT;
        self.ang += self.apply_inverse_inertia(force.1) * DT;
        self.damp_spin(controls);

        self.hit_ground(track, impacts);
        self.hit_obstacles(scenery, impacts);
        self.hit_walls(track, impacts);

        self.pos += self.vel * DT;
        self.rot = (Quat::from_scaled_axis(self.ang * DT) * self.rot).normalize();
    }

    /// Switches between forwards and reverse when nearly stopped.
    fn choose_direction(&mut self, controls: &Controls, speed: f32) -> bool {
        if self.gear > 0 && speed < 0.8 && controls.brake > 0.1 {
            self.gear = -1;
        } else if self.gear < 0 && controls.brake < 0.1 && speed > -2.0 {
            self.gear = 1;
        }
        self.gear < 0
    }

    fn steer(&mut self, input: f32, speed: f32) {
        let fast = speed.abs().max(1.0);
        let wheelbase = self.spec.front_axle + self.spec.rear_axle;
        // Enough lock for the tightest turn possible at this speed, plus slip.
        let limit = (wheelbase * 1.1 * self.spec.grip * GRAVITY / (fast * fast) + 0.15).min(0.58);
        let mut target = input.clamp(-1.0, 1.0) * limit;
        if speed > 6.0 {
            let sideways = self.vel.dot(self.rot * Vec3::X);
            let slide = sideways.atan2(speed);
            target += (slide * 0.6).clamp(-0.5, 0.5);
        }
        target += self.damage.pull();
        let rate = 6.0;
        let change = (target - self.steer_angle).clamp(-rate * DT, rate * DT);
        self.steer_angle = (self.steer_angle + change).clamp(-0.65, 0.65);
    }

    fn suspend(&mut self, track: &Track) {
        let up = self.up();
        let rest = self.spec.rest_length();
        let speed = self.vel.length();
        for i in 0..4 {
            let top = self.pos + self.rot * self.spec.strut(i);
            // Where the strut line meets the ground, found in two passes.
            let mut reach = rest;
            for _ in 0..2 {
                let at = top - up * reach;
                reach += (at.y - track.height(at.x, at.z)) / up.y.max(0.3);
            }
            let contact = top - up * reach;
            let surface = track.ground(contact.x, contact.z).surface().at_speed(speed);
            let bump = surface.bumps * bumpiness(contact.x, contact.z);

            let wheel = &mut self.wheels[i];
            wheel.surface = surface;
            wheel.contact = contact;
            let length = reach - self.spec.wheel_radius - bump;
            wheel.grounded = up.y > 0.2 && length < rest;
            wheel.length = length.clamp(rest - self.spec.travel - 0.05, rest);
            wheel.compression = if wheel.grounded { rest - length } else { 0.0 };
            wheel.angle = (wheel.angle + wheel.spin * DT) % std::f32::consts::TAU;
        }
    }

    /// Returns the total torque reaching the wheels.
    fn run_engine(&mut self, throttle: f32, clutch_open: bool, shift: bool) -> f32 {
        let spec = &self.spec;
        let ratio_of = |gear: i32| {
            spec.final_drive
                * if gear < 0 {
                    spec.reverse
                } else {
                    spec.gears[gear as usize - 1]
                }
        };
        const TO_RPM: f32 = 60.0 / std::f32::consts::TAU;
        let speed = self.speed().abs();
        let road_rpm = |gear: i32| speed / spec.wheel_radius * ratio_of(gear) * TO_RPM;

        self.shift_timer = (self.shift_timer - DT).max(0.0);
        if self.gear > 0 && self.shift_timer == 0.0 {
            let grounded = self.wheels.iter().any(|w| w.grounded);
            let (up, down) = match &self.gearbox {
                Some(gearbox) => (shift && !gearbox.is_held(), 0.4),
                None => (road_rpm(self.gear) > spec.redline * 0.93 && grounded, 0.72),
            };
            if self.gear < 6 && up {
                if let Some(gearbox) = &mut self.gearbox {
                    gearbox.shifted(self.rpm / spec.redline);
                }
                self.gear += 1;
                self.shift_timer = spec.shift_time;
            } else if self.gear > 1 && road_rpm(self.gear - 1) < spec.redline * down {
                self.gear -= 1;
                self.shift_timer = 0.1;
            }
        }

        let ratio = ratio_of(self.gear);
        let spin = self.wheels.iter().map(|w| w.spin.abs()).sum::<f32>() / 4.0;
        // The clutch slips at low speed so the engine can pull away.
        let launch = lerp(1000.0, 3400.0, throttle);
        let mut target = (spin * ratio * TO_RPM).max(launch).min(spec.redline * 1.02);
        let mut quickness = 14.0;
        let mut pull = 1.0;
        if let Some(gearbox) = &mut self.gearbox {
            gearbox.step(clutch_open, self.rpm / spec.redline, DT);
            pull = gearbox.pull();
            if clutch_open {
                target = Gearbox::free_revs(throttle, spec.redline);
                quickness = 3.5;
            }
        }
        self.rpm += (target - self.rpm) * (DT * quickness).min(1.0);

        if self.shift_timer > 0.0 || clutch_open || spin * ratio * TO_RPM > spec.redline {
            return 0.0;
        }
        // A hurt engine loses power slowly at first, then starts to cut out.
        let hurt = self.damage.engine;
        self.misfire = (self.misfire + DT * lerp(5.0, 9.0, hurt)) % 1.0;
        let power = if self.engine_firing() {
            1.0 - 0.5 * hurt * hurt
        } else {
            0.0
        };
        // The turbo needs revs and a moment to spin up.
        let blown = throttle * smoothstep(0.3, 0.55, self.rpm / spec.redline);
        let quickness = if blown > self.boost { 1.6 } else { 3.0 };
        self.boost += (blown - self.boost) * quickness * DT;
        let power = power * (1.0 + spec.turbo * self.boost);
        let direction = self.gear.signum() as f32;
        let engine_brake = if throttle < 0.05 && spin > 5.0 {
            -45.0
        } else {
            0.0
        };
        (spec.torque_at(self.rpm) * throttle * power * pull + engine_brake) * ratio * direction
    }

    /// Spring and tyre forces. Returns the total force and torque on the body.
    fn drive_tyres(&mut self, drive: f32, brake: f32, handbrake: bool) -> (Vec3, Vec3) {
        const WHEEL_INERTIA: f32 = 1.6;
        let spec = self.spec.clone();
        let let_spin = self.gearbox.as_ref().map_or(0.0, Gearbox::spin);
        let most = self.gearbox.as_ref().and_then(Gearbox::most);
        let up = self.up();
        let bump_stop = spec.travel;
        let (mut force, mut torque) = (Vec3::ZERO, Vec3::ZERO);
        let axle_spin = [
            (self.wheels[0].spin + self.wheels[1].spin) / 2.0,
            (self.wheels[2].spin + self.wheels[3].spin) / 2.0,
        ];

        for i in 0..4 {
            let front = i < 2;
            let mut wheel = self.wheels[i];
            let partner = self.wheels[i ^ 1].compression;
            let offset = wheel.contact - self.pos;
            let velocity = self.velocity_at(offset);

            let mut load = 0.0;
            if wheel.grounded {
                let closing = -velocity.dot(up);
                load = wheel.compression * spec.spring + closing * spec.damping;
                load += (wheel.compression - bump_stop).max(0.0) * spec.spring * 6.0;
                load += (wheel.compression - partner) * spec.anti_roll;
                load = load.clamp(0.0, spec.mass * GRAVITY * 3.0);
                force += up * load;
                torque += offset.cross(up * load);
            }

            // Limited-slip differentials pull each axle's wheels together, and
            // the centre one does the same for the two axles.
            let axle = usize::from(!front);
            let share = if front {
                spec.front_drive
            } else {
                1.0 - spec.front_drive
            };
            let carried = wheel.compression / (wheel.compression + partner).max(1e-4);
            let share = share * lerp(0.5, carried, spec.bias);
            let hurt = self.damage.wheels[i];
            let grip = load * wheel.surface.grip_of(&spec.tyres) * spec.grip * (1.0 - 0.4 * hurt);
            let mut part = drive * share;
            if let Some(most) = most {
                part = part.min(grip * spec.wheel_radius * most);
            }
            let mut shaft = part + (axle_spin[axle] - wheel.spin) * spec.diff_lock;
            if !handbrake {
                shaft += (axle_spin[1 - axle] - axle_spin[axle]) * spec.axle_lock;
            }

            let heading = if front { self.steer_angle } else { 0.0 };
            let ahead = self.rot * Vec3::new(heading.sin(), 0.0, -heading.cos());
            let side = self.rot * Vec3::new(heading.cos(), 0.0, heading.sin());
            let (roll, drift) = (velocity.dot(ahead), velocity.dot(side));
            let floor = roll.abs().max(SLIP_SPEED_FLOOR);
            if !handbrake {
                // Traction control: a tyre that is busy turning gets less
                // drive, so full throttle does not push the car wide.
                let turning = (drift / floor / wheel.surface.peak_slip).abs();
                let spinning = (wheel.spin * spec.wheel_radius - roll) * drive.signum()
                    / (floor * wheel.surface.peak_slip * 0.7);
                let allowed = lerp(1.2, 0.35 * spec.wheelspin, smoothstep(0.15, 0.8, turning))
                    + 9.0 * let_spin;
                shaft -= part * smoothstep(allowed * 0.6, allowed * 1.4, spinning);
            }
            // Hot, smoking tyres hold badly.
            let grip = grip * (1.0 - 0.75 * let_spin);
            let peak_long = wheel.surface.peak_slip * 0.7;

            let slip_long = (wheel.spin * spec.wheel_radius - roll) / floor / peak_long;
            let slip_side = -drift / floor / wheel.surface.peak_slip;
            let slip = slip_long.hypot(slip_side);
            let hold = grip * tyre_curve(slip, wheel.surface.slide) / slip.max(1e-4);
            let (push_long, push_side) = (slip_long * hold, slip_side * hold);
            wheel.slip = if wheel.grounded { slip } else { 0.0 };

            let balance = if front {
                spec.brake_front
            } else {
                1.0 - spec.brake_front
            } / 2.0;
            // Anti-lock: ease off once the tyre is past its best.
            let anti_lock = 1.0 - 0.85 * smoothstep(0.9, 1.5, -slip_long * roll.signum());
            let mut braking = brake * spec.brake_torque * balance * anti_lock;
            if handbrake && !front {
                braking += 4000.0;
            }

            // Solved partly implicitly, because tyres are too stiff to step
            // the wheel's spin forward directly.
            let stiffness = hold * spec.wheel_radius.powi(2) / (floor * peak_long);
            let mut spin = wheel.spin
                + DT * (shaft - push_long * spec.wheel_radius)
                    / (WHEEL_INERTIA + DT * (stiffness + 78.0));
            let stop = braking * DT / (WHEEL_INERTIA + DT * stiffness);
            spin -= spin.clamp(-stop, stop);
            wheel.spin = spin;

            if wheel.grounded {
                let rolling = -roll.clamp(-1.0, 1.0) * load * (wheel.surface.rolling + 0.06 * hurt);
                let grip_force = ahead * (push_long + rolling) + side * push_side;
                // Acting above the road, so hard cornering leans the car
                // instead of tipping it over.
                let raised = offset + up * spec.com_height * 0.55;
                force += grip_force;
                torque += raised.cross(grip_force);
            }
            self.wheels[i] = wheel;
        }
        (force, torque)
    }

    /// Calms rotation, mostly when the driver is not asking for it.
    fn damp_spin(&mut self, controls: &Controls) {
        let up = self.up();
        let grounded = self.wheels.iter().filter(|w| w.grounded).count() as f32 / 4.0;
        let yaw = self.ang.dot(up);
        let calm = if controls.handbrake {
            0.3
        } else {
            1.5 - 1.3 * controls.steer.abs()
        };
        // Catches a slide that is about to become a spin.
        let slide = self
            .vel
            .dot(self.rot * Vec3::X)
            .atan2(self.speed().max(4.0));
        let spinning_out = slide * yaw > 0.0 && !controls.handbrake;
        let catch = if spinning_out {
            9.0 * smoothstep(0.35, 0.75, slide.abs())
        } else {
            0.0
        };
        self.ang -= up * yaw * ((calm + catch) * grounded * DT).min(1.0);
        let tumble = self.ang - up * self.ang.dot(up);
        // In the air this stops small jumps from turning into somersaults.
        self.ang -= tumble * (lerp(1.6, 0.4, grounded) * DT);
    }

    fn hit_ground(&mut self, track: &Track, impacts: &mut Vec<Impact>) {
        let half = self.spec.half_size;
        for corner in 0..8 {
            let sign = |bit: i32| if corner & bit == 0 { -1.0 } else { 1.0 };
            let top = corner & 2 != 0;
            // The roof is narrower and shorter than the body.
            let taper = if top {
                Vec3::new(0.72, 1.0, 0.5)
            } else {
                Vec3::ONE
            };
            let low = if top { 0.0 } else { 0.34 };
            let local = half * taper * Vec3::new(sign(1), sign(2), sign(4)) + Vec3::Y * low;
            let offset = self.rot * local;
            let at = self.pos + offset;
            let depth = track.height(at.x, at.z) - at.y;
            if depth <= 0.0 {
                continue;
            }
            let normal = track.normal(at.x, at.z);
            let velocity = self.velocity_at(offset);
            let closing = -velocity.dot(normal);
            if closing > 0.0 {
                let slide = velocity + normal * closing;
                let spin = self
                    .apply_inverse_inertia(offset.cross(normal))
                    .cross(offset)
                    .dot(normal);
                let impulse = closing * 1.1 / (1.0 / self.spec.mass + spin);
                self.push(normal * impulse, offset);
                self.rub(slide, 0.4 * impulse, offset);
                self.report(local, normal, closing * 0.7, ObstacleKind::Solid, impacts);
            }
            self.pos += normal * depth * 0.25;
        }
    }

    fn hit_obstacles(&mut self, scenery: &Scenery, impacts: &mut Vec<Impact>) {
        let half = self.spec.half_size;
        let right = self.rot * Vec3::X;
        let across = Vec2::new(right.x, right.z).normalize_or(Vec2::X);
        let along = Vec2::new(-across.y, across.x);

        for obstacle in scenery.obstacles_near(self.pos.x, self.pos.z) {
            let to = obstacle.centre - Vec2::new(self.pos.x, self.pos.z);
            let local = Vec2::new(to.dot(across), to.dot(along));
            let closest = local.clamp(Vec2::new(-half.x, -half.z), Vec2::new(half.x, half.z));
            let gap = local - closest;
            if gap.length() >= obstacle.radius {
                continue;
            }
            // Pointing from the obstacle into the car.
            let (away, depth) = if gap.length() > 1e-3 {
                (-gap.normalize(), obstacle.radius - gap.length())
            } else {
                // Centre is inside the box: leave by the nearest side.
                let room = Vec2::new(half.x, half.z) - local.abs();
                if room.x < room.y {
                    (Vec2::new(-local.x.signum(), 0.0), room.x + obstacle.radius)
                } else {
                    (Vec2::new(0.0, -local.y.signum()), room.y + obstacle.radius)
                }
            };
            let normal = across * away.x + along * away.y;
            let normal = Vec3::new(normal.x, 0.0, normal.y);
            let point = across * closest.x + along * closest.y;
            // Level with the centre of mass, so hits spin the car but do not
            // flip it.
            let offset = Vec3::new(point.x, 0.0, point.y);
            let velocity = self.velocity_at(offset);
            let closing = -velocity.dot(normal);
            let local_point = Vec3::new(closest.x, -0.05, closest.y);

            // How much speed is lost, and how hard the hit feels.
            let flimsy = match obstacle.kind {
                ObstacleKind::Solid => None,
                ObstacleKind::Sign(_) => Some((0.03, 0.35)),
                ObstacleKind::Bush(_) => Some((0.08, 0.0)),
            };
            if let Some((slowing, feel)) = flimsy {
                if closing > 1.0 && !self.broken.contains(&obstacle.kind) {
                    self.broken.push(obstacle.kind);
                    self.vel *= 1.0 - slowing;
                    self.report(local_point, normal, closing * feel, obstacle.kind, impacts);
                }
                continue;
            }

            self.stop_against(local_point, offset, normal, depth, impacts);
        }
    }

    /// Corners and sides against the buildings of a city.
    fn hit_walls(&mut self, track: &Track, impacts: &mut Vec<Impact>) {
        let Some(city) = &track.city else {
            return;
        };
        let half = self.spec.half_size;
        let round = [-1.0, 0.0, 1.0].into_iter().flat_map(|x| {
            [-1.0, -0.5, 0.0, 0.5, 1.0].map(|z| Vec3::new(x * half.x, -0.05, z * half.z))
        });
        let deepest = round
            .map(|local| {
                let at = self.pos + self.rot * local;
                let (away, out) = city.to_wall(Vec2::new(at.x, at.z));
                (local, away, out)
            })
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((local, away, out)) = deepest.filter(|(_, away, _)| *away < 0.0) {
            let offset = (self.rot * local).with_y(0.0);
            self.stop_against(local, offset, Vec3::new(out.x, 0.0, out.y), -away, impacts);
        }
    }

    /// Bounces off something that does not give way, `depth` metres inside
    /// it. `offset` is where they touch, level with the centre of mass, and
    /// `normal` points into the car.
    fn stop_against(
        &mut self,
        local_point: Vec3,
        offset: Vec3,
        normal: Vec3,
        depth: f32,
        impacts: &mut Vec<Impact>,
    ) {
        let velocity = self.velocity_at(offset);
        let closing = -velocity.dot(normal);
        if closing > 0.0 {
            let slide = (velocity + normal * closing) * Vec3::new(1.0, 0.0, 1.0);
            let spin = self
                .apply_inverse_inertia(offset.cross(normal))
                .cross(offset)
                .dot(normal);
            let impulse = closing * 1.15 / (1.0 / self.spec.mass + spin);
            let before = self.vel.xz().length();
            self.push(normal * impulse, offset);
            self.rub(slide, 0.25 * impulse, offset);
            // A car stopped while driving uphill stops climbing too,
            // instead of carrying on into the air.
            if self.vel.y > 0.0 && before > 0.1 {
                self.vel.y *= (self.vel.xz().length() / before).min(1.0);
            }
            self.report(local_point, normal, closing, ObstacleKind::Solid, impacts);
        }

        self.pos += normal * depth;
    }

    /// Friction against a sliding contact. It can stop the slide but never
    /// reverse it, however hard the hit.
    fn rub(&mut self, slide: Vec3, limit: f32, offset: Vec3) {
        let along = slide.normalize_or_zero();
        let spin = self
            .apply_inverse_inertia(offset.cross(along))
            .cross(offset)
            .dot(along);
        let to_stop = slide.length() / (1.0 / self.spec.mass + spin);
        self.push(-along * limit.min(to_stop), offset);
    }

    fn report(
        &mut self,
        local_point: Vec3,
        push: Vec3,
        speed: f32,
        struck: ObstacleKind,
        impacts: &mut Vec<Impact>,
    ) {
        let impact = Impact {
            local_point,
            local_push: self.rot.inverse() * push,
            speed,
            struck,
        };
        let severity = impact.severity();
        if severity == 0.0 && struck == ObstacleKind::Solid {
            return;
        }
        if struck == ObstacleKind::Solid {
            self.damage.add(local_point, speed, &self.spec);
        }
        impacts.push(impact);
    }
}

/// Share of grip used at a given slip: climbs to 1, then eases to `slide`.
fn tyre_curve(slip: f32, slide: f32) -> f32 {
    if slip < 1.0 {
        slip * (2.0 - slip)
    } else {
        lerp(1.0, slide, smoothstep(1.0, 4.0, slip))
    }
}

/// Repeatable small-scale lumps, about -1 to 1.
fn bumpiness(x: f32, z: f32) -> f32 {
    ((x * 2.1).sin() + (z * 2.7 + x).sin() + (x * 4.3 - z * 3.9).sin()) / 3.0
}
