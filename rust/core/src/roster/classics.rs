//! Muscle cars and classics: more engine than brakes. And an airport's pod.

mod pod;

use super::*;

#[rustfmt::skip]
pub(super) const CARS: [Car; 11] = [
    Car {
        id: "muscle", name: "Muscle car", class: Class::Muscle,
        make: Make::ByHand(BodyShape::muscle_coupe, CarSpec::muscle_coupe, EngineVoice::EIGHT),
    },
    car("thunderhead", "Thunderhead", Class::Muscle,
        Look { long: 5.1, wide: 1.94, wheelbase: 2.95, paint: PURPLE, accent: WHITE, screen: [0.37, 0.5, 0.66, 0.86], wheel: 0.35, tread: 0.14,
            style: Style { tail: TailLamps::Bar, head: HeadLamps::Twin, wing: Wing::Lip, ..MUSCLE.style }, ..MUSCLE },
        Drive { mass: 1720.0, horsepower: 500.0, redline: 6200.0, grip: 1.4, slip: 2.6, top: 255.0, ..MUSCLE_DRIVE }),
    car("copperline", "Copperline", Class::Muscle,
        Look { long: 4.6, paint: GREEN, accent: CREAM, wheelbase: 2.74, screen: [0.39, 0.51, 0.67, 0.92], tail: 0.86,
            style: Style { head: HeadLamps::Round, tail: TailLamps::Blocks, hood: Hood::Plain, chrome: true, grille: Grille::Bars, stripes: Stripes::Line, ..MUSCLE.style }, ..MUSCLE },
        Drive { mass: 1430.0, horsepower: 325.0, redline: 6000.0, grip: 1.36, slip: 2.1, top: 230.0, ..MUSCLE_DRIVE }),
    car("brawler", "Brawler", Class::Muscle,
        Look { long: 4.8, wide: 1.95, high: 1.38, paint: GREY, accent: YELLOW, nose: 0.86, cowl: 0.96, tail: 1.0, wheel: 0.36, tread: 0.145, flare: 0.05, screen: [0.36, 0.48, 0.68, 0.84],
            style: Style { head: HeadLamps::Slim, tail: TailLamps::Bar, wing: Wing::Lip, stripes: Stripes::Top, ..MUSCLE.style }, ..MUSCLE },
        Drive { mass: 1750.0, horsepower: 600.0, redline: 6400.0, pull: Pull::Even, grip: 1.5, downforce: 0.6, brakes: 15.4, stiff: 1.05, slip: 2.3, top: 280.0, ..MUSCLE_DRIVE }),
    car("sundown", "Sundown", Class::Muscle,
        Look { long: 5.3, wide: 1.98, high: 1.32, wheelbase: 3.05, paint: PINK, accent: WHITE, nose: 0.8, cowl: 0.92, tail: 0.96, screen: [0.36, 0.44, 0.6, 0.62], doors: &[0.35], tread: 0.105,
            style: Style { cabin: Cabin::Open, head: HeadLamps::Twin, tail: TailLamps::Round, grille: Grille::Chrome, chrome: true, hood: Hood::Plain, stripes: Stripes::TwoTone, rims: Rims::Steel, ..MUSCLE.style }, ..MUSCLE },
        Drive { mass: 1910.0, horsepower: 340.0, redline: 5000.0, grip: 1.3, stiff: 0.7, slip: 2.0, brakes: 12.2, top: 215.0, ..MUSCLE_DRIVE }),
    car("marquise", "Marquise", Class::Muscle,
        Look { long: 4.7, wide: 1.7, high: 1.5, paint: MAROON, accent: CREAM, wheelbase: 2.85, nose: 0.88, cowl: 1.0, tail: 0.88, doors: &[0.12, 0.86], screen: [0.35, 0.43, 0.68, 0.78], wheel: 0.335,
            style: Style { grille: Grille::Slots, stripes: Stripes::TwoTone, ..CLASSIC.style }, ..CLASSIC },
        Drive { mass: 1420.0, horsepower: 225.0, redline: 5600.0, pull: Pull::Low, stiff: 0.8, voice: EngineVoice::SIX, ..CLASSIC_DRIVE }),
    car("penny", "Penny Roadster", Class::Muscle,
        Look { long: 3.75, wide: 1.54, high: 1.22, wheelbase: 2.2, wheel: 0.3, nose: 0.68, cowl: 0.82, tail: 0.78, paint: RED, accent: CREAM, screen: [0.43, 0.49, 0.6, 0.62], doors: &[0.45], tread: 0.075,
            style: Style { cabin: Cabin::Open, grille: Grille::Slots, stripes: Stripes::Line, ..CLASSIC.style }, ..CLASSIC },
        Drive { mass: 790.0, horsepower: 128.0, redline: 6200.0, grip: 1.33, top: 185.0, ..CLASSIC_DRIVE }),
    car("duchess", "Duchess", Class::Muscle,
        Look { long: 4.5, wide: 1.72, high: 1.24, wheelbase: 2.5, paint: SILVER, accent: MAROON, nose: 0.68, cowl: 0.85, tail: 0.78, screen: [0.44, 0.54, 0.68, 0.94], doors: &[0.58], wheel: 0.33, tread: 0.095,
            style: Style { grille: Grille::Bars, rims: Rims::Spokes(16), ..CLASSIC.style }, ..CLASSIC },
        Drive { mass: 1230.0, horsepower: 295.0, redline: 6400.0, grip: 1.38, brakes: 13.4, drag: 0.52, top: 250.0, voice: EngineVoice::SIX, ..CLASSIC_DRIVE }),
    car("cinder", "Cinder", Class::Muscle,
        Look { long: 4.4, paint: BLACK, accent: RED, wide: 1.82, high: 1.34, wheelbase: 2.65, wheel: 0.345, tread: 0.15, flare: 0.07, nose: 0.78, tail: 0.94, screen: [0.36, 0.5, 0.74, 0.95],
            style: Style { tail: TailLamps::Round, wing: Wing::Racing, stripes: Stripes::Sills, rims: Rims::Spokes(5), ..MUSCLE.style }, ..MUSCLE },
        Drive { mass: 1330.0, horsepower: 450.0, redline: 6800.0, pull: Pull::Even, grip: 1.45, downforce: 0.8, brakes: 14.2, slip: 2.4, stiff: 1.0, ..MUSCLE_DRIVE }),
    car("bluebell", "Bluebell", Class::Muscle,
        Look { long: 3.9, wide: 1.56, high: 1.46, wheelbase: 2.35, paint: SKY, accent: WHITE, nose: 0.74, cowl: 0.96, tail: 0.84, screen: [0.3, 0.41, 0.66, 0.88], roof: 0.76, tread: 0.075,
            style: Style { grille: Grille::Closed, stripes: Stripes::Line, ..CLASSIC.style }, ..CLASSIC },
        Drive { mass: 830.0, horsepower: 112.0, redline: 5600.0, grip: 1.32, top: 170.0, ..CLASSIC_DRIVE }),
    built("pod", "Shuttle pod", Class::Muscle, &pod::POD,
        Drive { mass: 850.0, horsepower: 105.0, redline: 8000.0, pull: Pull::Low, front: 0.0, grip: 1.36, stiff: 1.1, slip: 1.2, brakes: 13.4, drag: 0.8, top: 135.0, voice: EngineVoice::ELECTRIC, ..CLASSIC_DRIVE }),
];
