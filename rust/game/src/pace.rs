//! Keeps the frame rate up, and tells how much work a frame is.

use godot::classes::viewport::{RenderInfo, RenderInfoType};
use godot::classes::{RenderingServer, Time, Viewport};
use godot::prelude::*;

/// Slower than this for a while and the scene is drawn less sharply.
const SLOW: f32 = 52.0;
const PATIENCE: f32 = 1.5;
const STEP: f32 = 0.1;
const MOST: f32 = 0.3;

pub struct Pace {
    /// Smoothed frames per second.
    pub fps: f32,
    /// Taken off the resolution the quality level asks for.
    pub drop: f32,
    slow_for: f32,
    /// A drop that has been decided on but not carried out yet.
    pub waiting: bool,
}

impl Pace {
    pub fn new() -> Self {
        Self {
            fps: 60.0,
            drop: 0.0,
            slow_for: 0.0,
            waiting: false,
        }
    }

    /// Call once per frame.
    pub fn measure(&mut self, delta: f32) {
        self.fps += (1.0 / delta.max(1e-3) - self.fps) * (delta * 2.0).min(1.0);
    }

    /// Decides to lower the resolution after too many slow frames. Changing it
    /// stalls the graphics driver and may even crash it, so the caller waits
    /// until the next road is built and then clears `waiting`. It never goes
    /// back up by itself.
    pub fn ease(&mut self, delta: f32) {
        if self.fps > SLOW || self.waiting {
            self.slow_for = 0.0;
            return;
        }
        self.slow_for += delta;
        if self.slow_for < PATIENCE || self.drop + STEP > MOST + 0.01 {
            return;
        }
        self.slow_for = 0.0;
        self.drop += STEP;
        self.waiting = true;
    }
}

/// Draw calls and triangles of the last frame, for the scene and its shadows.
pub fn frame_cost(screen: &mut Gd<Viewport>) -> String {
    [
        ("scene", RenderInfoType::VISIBLE),
        ("shadows", RenderInfoType::SHADOW),
    ]
    .map(|(name, kind)| {
        let calls = screen.get_render_info(kind, RenderInfo::DRAW_CALLS_IN_FRAME);
        let triangles = screen.get_render_info(kind, RenderInfo::PRIMITIVES_IN_FRAME);
        format!("{name} {calls} draws {}k triangles", triangles / 1000)
    })
    .join(", ")
}

/// Watches for frames that stall, and for graphics pipelines built late.
#[derive(Default)]
pub struct Watch {
    last: u64,
    built: [u64; 4],
}

impl Watch {
    /// Says what held this frame up, if anything did.
    pub fn look(&mut self) -> Option<String> {
        use godot::classes::rendering_server::RenderingInfo as Info;
        let server = RenderingServer::singleton();
        let built = [
            Info::PIPELINE_COMPILATIONS_CANVAS,
            Info::PIPELINE_COMPILATIONS_MESH,
            Info::PIPELINE_COMPILATIONS_SURFACE,
            Info::PIPELINE_COMPILATIONS_DRAW,
        ]
        .map(|kind| server.get_rendering_info(kind));
        let now = Time::singleton().get_ticks_usec();
        let took = (now - self.last) / 1000;
        let new: [u64; 4] = std::array::from_fn(|i| built[i] - self.built[i]);
        (self.last, self.built) = (now, built);
        let [canvas, mesh, surface, draw] = new;
        (new != [0; 4]).then(|| {
            format!(
                "frame took {took} ms and built pipelines: {canvas} canvas, {mesh} mesh, \
                 {surface} surface, {draw} draw"
            )
        })
    }
}
