# Roadway Racer: game plan

Version 0.2, 31 December 2026. Numbers marked `[P]` are starting guesses to be tuned in playtests.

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
| View | 3D chase camera, near or far, from the bonnet or from the driver's seat |
| Handling | Arcade with depth |
| Engine | Godot 4 with game code in Rust (godot-rust) |
| Disciplines | Rally, street, circuit, off-road, drag |
| Opponents | AI and ghost times only; no multiplayer in version 1 |
| Tracks | Fixed seeds for the main section, random seeds elsewhere |
| Progression | Career with in-game credits, no real-money purchases |
| Art | Retro PS1 cars and textures; realistic sky, water and surfaces |
| Touch controls | Two pucks on bars: left/right steers, up accelerates and down brakes, each with a dead area in the middle |
| Cars | Original designs and names, generated from code, built with help from agents, with basic damage |
| First build | Vertical slice |

### One tension to confirm

"Retro PS1" and "as realistic as possible" pull in different directions. This plan resolves it like this: models stay low-poly with small, sharp-pixel textures, while lighting, sky, weather, water and road surfaces are done as realistically as a phone allows. PS1 quirks such as vertex wobble and warped textures are off by default and available as a setting.

## 3. Game structure

### Main section

40 events: five disciplines, each in four seasons, by day and at night. Pick a discipline by its picture, then a season and a time. Each event uses a hand-picked seed, so everyone gets the same track and times can be compared.

| Discipline | Format | Rivals |
| --- | --- | --- |
| Rally | Point-to-point stage against the clock | Times and a ghost |
| Street | City route with traffic-free closed roads | 5 to 7 AI cars `[P]` |
| Circuit | 3 laps `[P]` on a closed loop | 5 AI cars `[P]` |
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

Each car is an entry in one table: body dimensions and profile, wheel size and position, lights, spoiler and arch options, paint, and physics stats. A Rust generator turns the entry into a mesh with separate panels. Adding a car means adding an entry.

Agents draft cars class by class against one shared style sheet. Each draft has to pass automated checks (stat limits, triangle budget, no duplicate silhouettes) and a visual review of rendered turntable images. The first car is made by hand-tuning until it looks and drives well, and it becomes the reference for the rest.

Budget per car: 1,500 to 3,000 triangles `[P]`.

### Damage

Basic destruction, in three layers:

1. **Dents:** vertices move inward around the impact point.
2. **Parts:** bumpers, bonnet, doors and spoiler can loosen and fall off; glass cracks; lights break.
3. **Effect on driving:** harm grows with the energy of the crash, so knocks do almost nothing. A hurt engine loses power, then smokes and cuts out, and stops for good at 100%, which ends the stage. Each damaged wheel loses grip and drags, and a bent front wheel pulls the steering. A setting turns this off, leaving visual damage only.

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

The garage shows six bars: speed, pull, handling, brakes, grip and toughness, with the change previewed before buying. For tyres it shows grip on each kind of ground instead. A part is paid for once and can be swapped freely afterwards.

A single rating per car keeps events fair. Each event has a rating that its rivals have at the least, and they come within 30 of the player's when that is higher `[P]`. So upgrades help, but never by so much that a race is over at the start. Tyres do not count, as choosing the right ones is the player's own doing. The first hatchback is rated 300.

A test tries every part on every car where it should help and fails if it does not. The one exception: single-seaters hardly lean, so a differential does next to nothing for them.

### Credits

| Source or cost | Value `[P]` | Reason |
| --- | --- | --- |
| To start with | 500 and the rally hatch | The cheapest part at once, to learn what the garage does |
| Win an event | 1,000 a star in summer, up to 2,000 in winter, and a fifth more in the second event of a season | Sets the scale for all prices |
| Drag races | Half of that | They are over in 12 seconds |
| 2nd, 3rd, any other place | 60%, 45%, 30% | A bad race still moves you forward |
| Another drive with no better place and no new star | 50% once it is won, 20% in a drag race. Before that the usual prize, but no more than winning again | Stops grinding one event, or losing on purpose, being the best option |
| Repairs | Up to 40% of the prize | Crashing costs, but never leaves you with less |
| Parts | 400 to 2,800 | Half a win to nearly three |
| Cars slower than the first one | 900 to 4,000 | A change of style for a win or two |
| Quicker cars | 4,000 to 39,000 | Worked out from the rating, so the last bit of speed costs most |
| The two fastest cars | 61,600 and 91,000 | Long-term goal: all 40 events bring in about 30,000 for a careful driver, 96,000 for a good one and 175,000 with every star |

Each kind of race has four events, one for each season: summer, spring, autumn and winter. The next one opens with a third place, or a win in a drag race. Rally places are decided by five set times. Outside the career, any car can be tried.

Every finish earns one to three stars, by time. Each star pays the prize for the place once `[P]`. The pace is that of a careful computer driver: in a car like the rivals' for career events, and in your own for random roads. Two stars take 99% of its time and three stars 93% `[P]`; on the first three rally stages by day and at night there is up to 6% more time. In drag races the pace is perfect timing, and the shares are 108% and 103.5% `[P]`. An event that is already won pays half, unless it brings a new star. Random races pay 2 credits a star for each second of the pace, 50 at the least `[P]`, so about 240 for one star on a stage, against 300 to 1,000 in the easiest career event.

How daring the rivals are is measured for each road, so that the winner takes about 94% of the pace in the first event of a kind and 92% in the last. Winning and three stars therefore take about the same drive. On a rally stage the time to beat is 97% of the pace and third place 107%, plus 12% in summer, 8% in spring and 4% in autumn.

In the career a ghost drives at the pace of the next star. With three stars it is your own best drive.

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

All are in. Kerbs line the corners of circuits, except under snow. In winter the tarmac and cobbled sections are icy ones. Best times start again whenever the surfaces of a stage change.

### Seasons

| Season | Look | Driving |
| --- | --- | --- |
| Spring | Fresh green, showers, puddles | Changing grip |
| Summer | High sun, haze, dust | Dry and fast, loose gravel |
| Autumn | Low sun, fog, fallen leaves | Slippery leaf patches, mud |
| Winter | Snow, ice, short days | Low grip, tyre choice matters |

### Vegetation

Trees and plants are grown by code, not placed from a small set of copies. Leaves are flat textured planes ("leaf cards"), the approach used in games like BeamNG.

1. **Skeleton:** a branching algorithm grows the trunk and limbs towards light, with settings per species for height, spread, droop and branch density.
2. **Wood:** tapered tubes along the skeleton, with bark texture and normal map.
3. **Leaves:** clusters of crossed cards on the outer twigs, each showing a painted sprig rather than one leaf. Card normals point outward from the crown, so the tree is lit as one soft, rounded shape instead of a pile of flat planes.
4. **Leaf textures:** also generated: leaf outline, veins and colour variation, arranged into sprigs.
5. **Shading:** cut-out edges, light glowing through leaves, darker inner crown, and wind sway in the shader.

| Group | Species types |
| --- | --- |
| Conifers | Spruce, pine |
| Broadleaf | Oak-like, birch-like, poplar-like |
| Low plants | Bushes, ferns, heather, reeds by water |
| Ground cover | Grass tufts, wildflowers, fallen leaves |

Each species gets 6 to 10 variants `[P]`, then random scale, rotation and tint when placed. Seasons change the same tree: blossom and fresh green, full summer leaf, orange and thinning, bare branches or snow on the upper side.

Placement follows rules: denser away from the road, clearings, undergrowth at forest edges, reeds near water, nothing on the racing line. Trunks are solid; bushes and saplings slow the car and get flattened.

Speed on phones: three detail levels per tree, ending in a flat picture of the tree in the distance; two for grass, bushes, rocks, window frames and street lamps; shadows cast by simpler shapes than the ones on show, and painted on the ground beyond that; instanced drawing; cut-out rather than blended edges, which are cheaper and need no sorting. Budget: 1,500 triangles near, 300 mid, 4 far `[P]`.

Quality check: every species is rendered from several sides in all four seasons and reviewed before it goes into a track.

## 7. Graphics

| Feature | Approach |
| --- | --- |
| Sky | HDR sky images for lighting, with a sky shader for moving clouds and weather |
| Normal maps | Road surfaces, water and car panels, generated or CC0 textures |
| Water | Moving normal maps, depth colour, shore foam, spray from tyres |
| Refraction | Water shader reads the screen and depth textures |
| Planar reflection | A second, mirrored camera renders to a texture. Godot has no built-in node for this, so it is custom |
| Wet road | Darker, glossier surface with sky reflection; puddles use the water shader |
| Lighting | One sun with shadows, season colour grading, headlights at dusk |

### Effects list

The reference scene is a winter evening rally stage through forest beside a frozen lake. It uses all twelve effects, so it doubles as the graphics test track.

| # | Effect | Purpose | Windows (Forward+ renderer) | Phone (Mobile renderer) |
| --- | --- | --- | --- | --- |
| 1 | Procedural noise | Turns flat white ground into snow | Noise in the ground shader | Same noise baked to a texture |
| 2 | Normal maps | Presses tyre tracks into the surface | Tracks drawn into a trail map that dents snow, mud and gravel | Track strips with a normal map behind each wheel |
| 3 | Roughness map | Separates shiny ice from matte rubber | Yes | Yes |
| 4 | Ambient occlusion | Shade under trees and cars | Screen-space (SSAO) | Baked into models at generation, plus soft blobs under trees and cars |
| 5 | HDRI sky | Evening sky lighting | HDR sky image, one per season and time of day | Same image, smaller |
| 6 | Soft shadows | Forest shadows across the road | Shadows that soften with distance (PCSS) | Filtered shadows at short range |
| 7 | Planar reflection | Turns lake and ice into a mirror | Mirrored camera, full rate | Low resolution, half rate; sky only on Low |
| 8 | Subsurface scattering | Makes snow glow slightly in the light | Built-in effect | Imitated in the snow shader with backlight and a soft tint |
| 9 | Particles | Kicks snow spray off the wheels | GPU particles | Same, fewer |
| 10 | Volumetric light | Visible headlight beams | Volumetric fog | Transparent beam cones |
| 11 | Motion blur | Sense of speed | Per-object blur, custom effect | Light radial blur at the screen edges, off on Low |
| 12 | Colour grade | Film look | Tone mapping and a colour table per season | Same |

Godot's Mobile renderer has no SSAO, subsurface scattering, volumetric fog or directional PCSS, and does not normally produce the motion vectors that per-object blur needs. That is why those rows have phone versions. Motion blur can be turned off on every platform, because it makes some players feel sick.

HDR sky images must be CC0 or rendered from our own sky shader, and their sizes count against the download target.

### Street reference scene (milestone 3)

A wet city street at night, built after the forest scene and used to test street racing.

| # | Effect | Purpose | How |
| --- | --- | --- | --- |
| 1 | Procedural instancing | Builds the street from thousands of repeated copies | Building, window, kerb and lamp pieces placed by the generator and drawn in batches, as the forest is now |
| 2 | PBR textures | Bricks, rust, and scratches on the car | Generated colour, normal, roughness and metal maps; scratches appear where the car has been hit |
| 3 | Planar reflections | Turns the wet road into a mirror | The mirrored camera from the lake, broken up by puddle shapes and road roughness |
| 4 | Emissive bloom | Lights up signs and windows | Glowing materials with Godot's glow effect, which both renderers support |
| 5 | Volumetric light | Makes light beams visible in the air | Volumetric fog on Windows, transparent beam cones on phones |

### Quality settings

Planar reflection draws much of the scene twice, so it is tiered with the other costly effects:

| Setting | Reflections | Refraction | Shadows | Target |
| --- | --- | --- | --- | --- |
| Low | Sky only | Off | Shortest range | 30 fps on older phones `[P]` |
| Medium | Half-rate, low resolution, cars and large scenery | On | Short range | 60 fps on mid-range phones `[P]` |
| High | Full-rate, higher resolution | On | Long range | 60 fps on Windows `[P]` |

## 8. Controls

| Action | Touch | Gamepad | Keyboard |
| --- | --- | --- | --- |
| Steer | Left puck, slides sideways on its bar | Left stick | A/D or arrows |
| Accelerate | Right puck, up | Right trigger | W or up |
| Brake and reverse | Right puck, down | Left trigger | S or down |
| Handbrake | Handbrake button | A / Cross | Space |
| Reset car | Button | Y / Triangle | R |
| Camera | Button | Right bumper | C |
| Next radio station | Button | Left bumper | M |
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
- **Renderer:** Forward+ on Windows, for the effects phones cannot run, and Mobile on Android. Compatibility is a fallback to test for old phones.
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

**1. Vertical slice.** One car, one generated rally stage in summer with the first generated trees (one conifer, one broadleaf) and grass, touch, gamepad and keyboard, pace notes, timer, basic damage.
Done when: you finish a stage on both platforms and the driving is fun enough to repeat. No content work starts before this.

**2. World.** All surfaces, four seasons, all vegetation, water, the twelve effects in section 7, quality tiers. The winter forest reference scene comes first. Done so far: four seasons, lakes, every plant in the table in section 6, every road surface, aquaplaning, the twelve effects, quality tiers, a basic main menu, rocks beside the road, worn road surfaces with ruts, holes, cracks and patches, woods and shadows out to the horizon, start lamps, and a second car (rear-wheel-drive muscle coupe) to compare handling. Still to come: a frame-rate reading from the phone.
Done when: the medium tier holds its frame-rate target on your phone.

**3. Racing.** The other four disciplines, AI rivals, ghosts, random races with seed codes. The night street reference scene in section 7 comes with street racing. Done so far: a ghost of your best drive on rally stages, a five-letter code for every race, circuits with laps and kerbs, off-road loops with jumps, five rivals who overtake and bump, a menu with its own pages for the race and the car, street racing round the blocks of a wet city at night, cars with reflecting paint, chrome and lamps with depth, and drag races over a quarter mile with starts and gear changes to time. That completes this milestone.

**4. Garage and career.** Upgrades, credits, saving, the 20 events. Done: all of these, with paint colours, tail lamps with real depth, and a loading screen that moves and tells what it is doing.

**5. Full roster.** 80 cars. Done: ten cars in each of eight classes, each with its own body, weight, power, gears, grip and driven wheels, and rivals from the class of the player's car. Tests drive every car round a circuit and an off-road loop, try every part on every car, and hold them to a triangle budget. Garage prices follow the rating. Every car also has an interior made to its measurements, with doors, seats, a wheel and dials that move. A test looks every way from each driver's seat for gaps.

**6. Release.** Sound and music, balancing, settings polish, release builds. Done so far: a radio with six stations whose songs are composed while driving, volume settings for music and car, a handbrake that stops the car as well as sliding it, views that no longer cut into the car, simpler shapes in the distance that let everything be drawn further out, and builds with the release version of the engine. Also a career of picture cards with day and night events, a garage apart from the shop, vibration for lost grip and rough ground, settings for resolution, UI scale, vibration and three kinds of touch steering, and a Mac version. An iPhone version was tried and dropped. All cars, and their insides, are now shaped after real ones that you approved, without badges or real names, and an airport pod joined the classics. Races give stars by time, and prices, prizes and rivals have had their final balancing. Still to come: a signing key of your own.

## 13. Open questions

- Is the art compromise in section 2 what you meant?
- Which controller will you test with? (The test phone has a Tensor G6.)
