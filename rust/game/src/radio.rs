//! The radio: a thread makes the music, and this passes it on to Godot.

use std::sync::mpsc::{Receiver, sync_channel};

use godot::classes::{
    AudioEffectHardLimiter, AudioServer, AudioStreamGenerator, AudioStreamGeneratorPlayback,
    AudioStreamPlayer, Time,
};
use godot::prelude::*;
use racer_core::music::{Broadcast, Piece, RATE, Station};

use crate::settings::{Loudness, Settings};

/// Everything but the radio is heard through this.
pub const CAR: &str = "Car";
const RADIO: &str = "Radio";

/// Seconds that can be waiting to be heard, for when the game is busy loading.
const AHEAD: f32 = 3.0;
/// Bars that can be waiting to be passed on.
const BARS: usize = 3;
/// Most to pass on at once, so that no frame takes long.
const AT_ONCE: usize = RATE / 4;
/// Seconds that the name of a song is shown.
const SHOWN: f32 = 5.0;
/// Decibels that everything is raised by. What gets too loud is held back.
const RAISED: f32 = 5.0;
/// Quieter by this many decibels behind a pause.
const HUSH: f32 = 9.0;

/// What the player sees of the radio.
#[derive(Clone, Default, PartialEq)]
pub struct Playing {
    pub station: String,
    pub song: String,
}

pub struct Radio {
    pub player: Gd<AudioStreamPlayer>,
    /// The station that is on.
    station: Option<Station>,
    pieces: Option<Receiver<Piece>>,
    /// What is left of the piece being passed on.
    piece: Vec<Vector2>,
    song: String,
    /// Seconds left to show what is on.
    shown: f32,
}

/// Sets up the two channels. Has to come before anything makes a sound.
pub fn add_channels() {
    let mut server = AudioServer::singleton();
    if server.get_bus_effect_count(0) == 0 {
        let mut limiter = AudioEffectHardLimiter::new_gd();
        limiter.set_pre_gain_db(RAISED);
        limiter.set_ceiling_db(-0.5);
        server.add_bus_effect(0, &limiter);
    }
    for name in [CAR, RADIO] {
        if server.get_bus_index(name) < 0 {
            server.add_bus();
            let last = server.get_bus_count() - 1;
            server.set_bus_name(last, name);
        }
    }
}

fn set_loudness(channel: &str, loudness: Loudness) {
    let mut server = AudioServer::singleton();
    let channel = server.get_bus_index(channel);
    server.set_bus_mute(channel, loudness == Loudness::Off);
    server.set_bus_volume_db(channel, loudness.decibels());
}

impl Radio {
    /// Its player still has to be added to the scene.
    pub fn new() -> Radio {
        let mut stream = AudioStreamGenerator::new_gd();
        stream.set_mix_rate(RATE as f32);
        stream.set_buffer_length(AHEAD);
        let mut player = AudioStreamPlayer::new_alloc();
        player.set_stream(&stream);
        player.set_bus(RADIO);
        Radio {
            player,
            station: None,
            pieces: None,
            piece: Vec::new(),
            song: String::new(),
            shown: 0.0,
        }
    }

    /// Follows the settings: which station is on, and how loud everything is.
    pub fn obey(&mut self, settings: &Settings) {
        set_loudness(CAR, settings.effects);
        set_loudness(RADIO, settings.music);
        // Nobody would hear it, so save the work.
        let station = settings.station.filter(|_| settings.music != Loudness::Off);
        if station != self.station {
            self.tune_in(station);
        }
    }

    fn tune_in(&mut self, station: Option<Station>) {
        self.station = station;
        self.song.clear();
        self.piece.clear();
        self.shown = SHOWN;
        // Starting afresh also throws out what was waiting to be heard.
        self.player.stop();
        self.pieces = station.map(|station| {
            // Another song each time.
            let number = Time::singleton().get_unix_time_from_system() as u32;
            let (send, pieces) = sync_channel(BARS);
            std::thread::spawn(move || {
                for piece in Broadcast::new(station, number) {
                    // Fails once the radio is tuned to something else.
                    if send.send(piece).is_err() {
                        break;
                    }
                }
            });
            self.player.play();
            pieces
        });
    }

    pub fn hush(&mut self, hushed: bool) {
        self.player.set_volume_db(if hushed { -HUSH } else { 0.0 });
    }

    /// Has to be called every frame.
    pub fn play(&mut self, delta: f32) {
        self.shown = (self.shown - delta).max(0.0);
        let Some(pieces) = &self.pieces else {
            return;
        };
        let Some(mut playback) = self
            .player
            .get_stream_playback()
            .and_then(|p| p.try_cast::<AudioStreamGeneratorPlayback>().ok())
        else {
            return;
        };
        let mut room = (playback.get_frames_available() as usize).min(AT_ONCE);
        while room > 0 {
            if self.piece.is_empty() {
                let Ok(piece) = pieces.try_recv() else {
                    return;
                };
                self.piece = piece
                    .frames
                    .iter()
                    .rev()
                    .map(|[left, right]| Vector2::new(*left, *right))
                    .collect();
                if let Some(song) = piece.song {
                    self.song = song;
                    self.shown = SHOWN;
                }
            }
            // It is kept back to front, to take the start off cheaply.
            let some = room.min(self.piece.len());
            let rest = self.piece.len() - some;
            let next: PackedVector2Array = self.piece.drain(rest..).rev().collect();
            playback.push_buffer(&next);
            room -= some;
        }
    }

    pub fn playing(&self) -> Playing {
        Playing {
            station: self.station.map_or("Radio off".into(), |station| {
                format!("{}, {}", station.name(), station.plays())
            }),
            song: self.song.clone(),
        }
    }

    /// The same, for a while after it changed.
    pub fn news(&self) -> Option<Playing> {
        (self.shown > 0.0).then(|| self.playing())
    }
}
