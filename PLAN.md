# Mini Racer: game plan

Version 0.1, 31 December 2026. Numbers marked `[P]` are starting guesses to be tuned in playtests.

## 1. What the game is

A small, downloadable street and rally racing game for Android and Windows. Cars and tracks look like a late-1990s console racer, under modern skies, water and lighting. Driving is arcade-style, but the surface, season and fitted parts change how a car behaves.

Design pillars, used to settle later arguments:

1. **You can feel the surface.** Gravel, snow and wet tarmac drive differently and look different.
2. **Every part is a trade.** An upgrade that helps one thing usually costs another.
3. **Quick to start.** A race begins within a few taps and lasts 2 to 5 minutes `[P]`.
4. **Runs on an ordinary phone.** A visual effect that breaks the frame rate gets a cheaper version.

## 2. Decisions so far

| Topic | Choice |
| --- | --- |
| View | 3D chase camera |
| Handling | Arcade with depth |
| Engine | Godot 4 with game code in Rust (godot-rust) |
| Disciplines | Rally, street, circuit, off-road, drag |
| Opponents | AI and ghost times only; no multiplayer in version 1 |
| Tracks | Fixed seeds for the main section, random seeds elsewhere |
| Progression | Career with in-game credits, no real-money purchases |
| Art | Retro PS1 cars and textures; realistic sky, water and surfaces |
| Touch steering | Left and right buttons, auto-accelerate on |
| Cars | Original designs and names, generated from code, built with help from agents, with basic damage |
| First build | Vertical slice |

### One tension to confirm

"Retro PS1" and "as realistic as possible" pull in different directions. This plan resolves it like this: models stay low-poly with small, sharp-pixel textures, while lighting, sky, weather, water and road surfaces are done as realistically as a phone allows. PS1 quirks such as vertex wobble and warped textures are off by default and available as a setting.

## 3. Game structure

### Main section

A grid of 20 events: five disciplines, each in four seasons. Each event uses a hand-picked seed, so everyone gets the same track and times can be compared.

| Discipline | Format | Rivals |
| --- | --- | --- |
| Rally | Point-to-point stage against the clock | Times and a ghost |
| Street | City route with traffic-free closed roads | 5 to 7 AI cars `[P]` |
| Circuit | 3 laps `[P]` on a closed loop | 7 AI cars `[P]` |
| Off-road | Short mixed-surface loop with jumps | 5 AI cars `[P]` |
| Drag | Straight sprint; timing of launch and gear shifts | 1 AI car |

### Other modes

- **Random race:** pick discipline, season, weather and length; get a seed code you can share or retype.
- **Time trial:** replay any seed against your own ghost.
- **Garage:** buy, upgrade, paint and repair cars.

### Loops

- **Seconds:** read the next corner, brake or drift, feel the grip, see the split time.
- **Session:** enter an event, place, earn credits, fit a part, try again.
- **Career:** work up through car classes and unlock later events in each discipline.

## 4. Cars

### Classes

Eight classes with 10 cars each, 80 in total: hatchback, saloon, SUV, sports car, racing car, rally special, pickup and off-road, muscle and classic.

Ten cars in one class must feel different, so each gets its own mix of weight, power, drive layout (front, rear or four-wheel), gearing and grip, plus its own body shape.

### How they are built

Each car is a data file: body dimensions and profile, wheel size and position, lights, spoiler and arch options, paint, and physics stats. A Rust generator turns the file into a mesh with separate panels. Adding a car means adding a file.

Agents draft cars class by class against one shared style sheet. Each draft has to pass automated checks (stat limits, triangle budget, no duplicate silhouettes) and a visual review of rendered turntable images. The first car is made by hand-tuning until it looks and drives well, and it becomes the reference for the rest.

Budget per car: 1,500 to 3,000 triangles `[P]`.

### Damage

Basic destruction, in three layers:

1. **Dents:** vertices move inward around the impact point.
2. **Parts:** bumpers, bonnet, doors and spoiler can loosen and fall off; glass cracks; lights break.
3. **Effect on driving:** heavy damage cuts power or pulls the steering. A setting turns this off, leaving visual damage only.

Cones, fences, signs and hay bales break or scatter when hit.

## 5. Upgrades and tuning

| Slot | Options | Helps | Costs |
| --- | --- | --- | --- |
| Engine | Intake, exhaust, engine map, turbo | Acceleration, top speed | Turbo adds lag; more power means more wheelspin |
| Gearbox | Short, standard, long | Short: acceleration. Long: top speed | The other of the two |
| Differential | Open, limited-slip, rally | Traction out of corners | Turn-in |
| Tyres | Road, sport, slick, gravel, mud, winter, studded | Grip on the matching surface | Grip elsewhere |
| Suspension | Low and stiff, standard, long travel | Stiff: tarmac response. Long: bumps and jumps | The reverse |
| Brakes | Three levels | Stopping distance | Price |
| Weight | Three levels of stripping | Acceleration and handling | Durability |
| Aero | Splitter and wing sizes | High-speed grip | Top speed |

The garage shows six bars: speed, acceleration, handling, braking, grip (per surface) and durability, with the change previewed before buying.

A single performance rating per car keeps events fair: each event has a rating cap, and AI rivals are picked near the player's rating.

### Credits

| Source or cost | Starting value `[P]` | Reason |
| --- | --- | --- |
| Win an event | 1,000 | Sets the scale for all prices |
| Finish without winning | 300 to 600 | A bad race still moves you forward |
| Repeat win | 50% | Stops grinding one event being the best option |
| Tier 1 part | 500 to 1,500 | Roughly one win |
| Starter-class car | 3,000 to 5,000 | A few events |
| Top-class car | 25,000 or more | Long-term goal |

What counts as broken: a player who cannot afford anything after three races, or one setup that wins every discipline.

## 6. Tracks, surfaces and seasons

### Generation

1. A seed drives a fixed random number generator.
2. Control points are laid out according to discipline (loop, stage, street grid or straight).
3. A spline is fitted, then rejected and retried if corners are too tight, it crosses itself wrongly or slopes are too steep.
4. Height, width, banking and jumps are added.
5. Surfaces are painted in sections.
6. Scenery is placed to suit the biome and season.
7. Pace notes and AI racing lines are derived from the finished spline.

The generator has a version number. Tests store fingerprints of known seeds so an update cannot silently change the main-section tracks.

### Surfaces

Dry tarmac, wet tarmac, cobbles, kerbs, gravel, dirt, mud, sand, grass, snow, ice and standing water. Each has its own grip, rolling drag, sound, tyre marks and particles. Standing water adds aquaplaning.

### Seasons

| Season | Look | Driving |
| --- | --- | --- |
| Spring | Fresh green, showers, puddles | Changing grip |
| Summer | High sun, haze, dust | Dry and fast, loose gravel |
| Autumn | Low sun, fog, fallen leaves | Slippery leaf patches, mud |
| Winter | Snow, ice, short days | Low grip, tyre choice matters |

## 7. Graphics

| Feature | Approach |
| --- | --- |
| Sky | Sky shader with sun position, clouds and weather per season |
| Normal maps | Road surfaces, water and car panels, generated or CC0 textures |
| Water | Moving normal maps, depth colour, shore foam, spray from tyres |
| Refraction | Water shader reads the screen and depth textures |
| Planar reflection | A second, mirrored camera renders to a texture. Godot has no built-in node for this, so it is custom |
| Wet road | Darker, glossier surface with sky reflection; puddles use the water shader |
| Lighting | One sun with shadows, season colour grading, headlights at dusk |

Planar reflection draws much of the scene twice, so it is tiered:

| Setting | Reflections | Refraction | Shadows | Target |
| --- | --- | --- | --- | --- |
| Low | Sky only | Off | Blob under cars | 30 fps on older phones `[P]` |
| Medium | Half-rate, low resolution, cars and large scenery | On | Short range | 60 fps on mid-range phones `[P]` |
| High | Full-rate, higher resolution | On | Long range | 60 fps on Windows `[P]` |

## 8. Controls

| Action | Touch | Gamepad | Keyboard |
| --- | --- | --- | --- |
| Steer | Left and right buttons | Left stick | A/D or arrows |
| Accelerate | Automatic (can be manual) | Right trigger | W or up |
| Brake and reverse | Brake button | Left trigger | S or down |
| Drift and handbrake | Drift button | A / Cross | Space |
| Reset car | Button | Y / Triangle | R |
| Camera | Button | Right bumper | C |
| Pause | Button | Start | Esc |

Settings offer a virtual wheel and tilt steering, button size and position, remapping, steering assist and braking assist. On-screen buttons hide when a controller is in use.

## 9. Menus and in-race display

Character: a late-1990s rally broadcast. Timing tables, stage cards and service-park garage screens, with flat solid panels and one highlight colour.

The signature element is a **pace-note strip** at the top of the screen showing the next corners, built from the real track data.

Screens: title, main section grid, random race setup, garage (cars, upgrades, paint), race, results, settings.

In race: speed and gear, position or split time, pace notes, minimap, damage indicator. Nothing sits where thumbs rest.

Rules: touch targets at least 48 dp and larger for driving buttons, readable contrast over any sky, full menu use by gamepad and keyboard with visible focus, a reduced camera shake setting, and safe areas for notched phones. Fonts are chosen during the build and their licences recorded.

## 10. Technical design

- **Engine:** Godot 4.7 with the `godot` Rust crate 0.5.6, which covers Godot API 4.2 to 4.7.
- **Renderer:** Godot's Mobile renderer on both platforms, with Compatibility as a fallback to test for old phones.
- **Physics:** a custom raycast-wheel car model in Rust with a fixed time step, rather than Godot's built-in vehicle node, so that drift and surfaces can be tuned directly.

```
rust/core/     track generation, car data, upgrades, economy, damage rules (no Godot; unit tested)
rust/game/     Godot bindings: car physics, AI, mesh building
godot/         scenes, menus, shaders, audio, export presets
data/          cars, parts, events, surfaces
```

Saves are a versioned local file. The game needs no internet, account or analytics.

### Packaging

- Windows: a zip with the game and its libraries, x86_64.
- Android: a signed APK you can install directly, arm64. A Play Store release can come later.
- The Android signing key stays with you and is never committed.
- Size target: under 150 MB `[P]`.

## 11. Risks

| Risk | Why | Response |
| --- | --- | --- |
| Android build fails or is flaky | godot-rust calls Android support experimental, with limited documentation | Prove it first, in milestone 0. If it fails, choose between GDScript with Godot or Bevy before building more |
| Water and reflections are too slow | A second render pass is expensive on phones | Quality tiers; measure on a real phone early |
| 80 cars feel alike | Generated bodies can converge | Silhouette and stat checks, class-by-class review |
| Scope | 80 cars, 5 disciplines and 4 seasons is large for a small game | Build in milestones; each one is playable |
| Device testing | The build container has no phone and no Windows machine | You test each build on real hardware and report back |

## 12. Milestones

**0. Toolchain proof.** An empty Godot project with one Rust class, exported to Windows and to an Android APK.
Done when: it launches on your phone and PC, and your controller is detected on both.

**1. Vertical slice.** One car, one generated rally stage in summer, touch, gamepad and keyboard, pace notes, timer, basic damage.
Done when: you finish a stage on both platforms and the driving is fun enough to repeat. No content work starts before this.

**2. World.** All surfaces, four seasons, sky, water, reflections, refraction, quality tiers.
Done when: the medium tier holds its frame-rate target on your phone.

**3. Racing.** The other four disciplines, AI rivals, ghosts, random races with seed codes.

**4. Garage and career.** Upgrades, credits, saving, the 20 events.

**5. Full roster.** 80 cars.

**6. Release.** Sound and music, balancing, settings polish, release builds.

## 13. Open questions

- Is the art compromise in section 2 what you meant?
- What phone will you test on, and which controller?
- Working title: keep "Mini Racer"?
- Sound: original synthesised engine sounds, or CC0 recordings?
