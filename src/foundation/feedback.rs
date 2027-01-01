//! Windows Phone Metro sound effects, DTMF dialer tones, and haptic feedback.
//!
//! Synthesizes compact in-memory 16-bit PCM WAV buffers lazily via [`OnceLock`]
//! and dispatches audio/haptic actions only when an active NSH reactive runtime
//! is present so plain unit tests outside an engine never panic.

use std::{
    cell::RefCell,
    collections::HashMap,
    f32::consts::TAU,
    rc::Rc,
    sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};

use nsh_core::prelude::*;

/// Windows Phone system sound effect identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PropEnum)]
#[non_exhaustive]
pub enum WpSound {
    /// Crisp Metro UI tap click.
    Tap,
    /// Soft Word Flow keyboard key tap.
    Key,
    /// Descending screen lock chime.
    Lock,
    /// Ascending screen unlock chime.
    Unlock,
    /// Lumia camera mechanical shutter click.
    Shutter,
    /// Dual-note Windows Phone notification chime.
    Notify,
    /// Low double-pulse error tone.
    Error,
    /// ITU-T DTMF tone for digit `'0'`.
    Dtmf0,
    /// ITU-T DTMF tone for digit `'1'`.
    Dtmf1,
    /// ITU-T DTMF tone for digit `'2'`.
    Dtmf2,
    /// ITU-T DTMF tone for digit `'3'`.
    Dtmf3,
    /// ITU-T DTMF tone for digit `'4'`.
    Dtmf4,
    /// ITU-T DTMF tone for digit `'5'`.
    Dtmf5,
    /// ITU-T DTMF tone for digit `'6'`.
    Dtmf6,
    /// ITU-T DTMF tone for digit `'7'`.
    Dtmf7,
    /// ITU-T DTMF tone for digit `'8'`.
    Dtmf8,
    /// ITU-T DTMF tone for digit `'9'`.
    Dtmf9,
    /// ITU-T DTMF tone for `'*'`.
    DtmfStar,
    /// ITU-T DTMF tone for `'#'`.
    DtmfHash,
    /// Classic Windows Phone chime ringtone motif.
    Ringtone,
    /// Classic Nokia Tune ringtone (`180 BPM`, triangle wave).
    NokiaTune,
    /// Lumia Calling melodic ringtone (`140 BPM`, sine wave).
    LumiaCalling,
    /// Bright Xylophone triad ringtone (`200 BPM`, sine wave).
    Xylophone,
    /// Two-note Windows Ding notification chime (`120 BPM`, sine wave).
    WindowsDing,
    /// Classic Windows Phone Chimes ringtone (`160 BPM`, sine wave).
    Chimes,
    /// Crisp Digital pulse ringtone (`240 BPM`, square wave).
    Digital,
    /// Ascending Beacon arpeggio ringtone (`100 BPM`, sine wave).
    Beacon,
    /// Urgent Alarm Classic square-wave ringtone (`300 BPM`, square wave).
    AlarmClassic,
}

const BUILTIN_RINGTONES: [WpSound; 8] = [
    WpSound::NokiaTune,
    WpSound::LumiaCalling,
    WpSound::Xylophone,
    WpSound::WindowsDing,
    WpSound::Chimes,
    WpSound::Digital,
    WpSound::Beacon,
    WpSound::AlarmClassic,
];

/// Returns the 8 built-in synthesized Windows Phone classic ringtones.
pub fn builtin_ringtones() -> &'static [WpSound] {
    &BUILTIN_RINGTONES
}

fn ringtone_name(sound: WpSound) -> &'static str {
    match sound {
        WpSound::NokiaTune => "nokia-tune",
        WpSound::LumiaCalling => "lumia-calling",
        WpSound::Xylophone => "xylophone",
        WpSound::WindowsDing => "windows-ding",
        WpSound::Chimes => "chimes",
        WpSound::Digital => "digital",
        WpSound::Beacon => "beacon",
        WpSound::AlarmClassic => "alarm-classic",
        _ => "ringtone",
    }
}

/// Windows Phone tactile haptic feedback kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PropEnum)]
#[non_exhaustive]
pub enum WpHaptic {
    /// Light impact pulse.
    Light,
    /// Medium impact pulse.
    Medium,
    /// Heavy impact pulse.
    Heavy,
    /// Subtle selection tick.
    Selection,
    /// Task completion success feedback.
    Success,
    /// Caution / warning feedback.
    Warning,
    /// Error / rejection feedback.
    Error,
}

static SOUNDS_ENABLED: AtomicBool = AtomicBool::new(true);
static VIBRATE_ENABLED: AtomicBool = AtomicBool::new(true);

const SAMPLE_RATE: u32 = 22_050;

static WAV_CACHE: [OnceLock<Vec<u8>>; 28] = [const { OnceLock::new() }; 28];

#[derive(Clone, Default)]
struct SoundCache(Rc<RefCell<HashMap<WpSound, Sound>>>);

/// Updates global Windows Phone feedback preferences for sound effects and haptics.
pub fn set_feedback_prefs(sounds: bool, vibrate: bool) {
    SOUNDS_ENABLED.store(sounds, Ordering::Relaxed);
    VIBRATE_ENABLED.store(vibrate, Ordering::Relaxed);
}

/// Returns the current `(sounds_enabled, vibrate_enabled)` feedback preferences.
pub fn feedback_prefs() -> (bool, bool) {
    (
        SOUNDS_ENABLED.load(Ordering::Relaxed),
        VIBRATE_ENABLED.load(Ordering::Relaxed),
    )
}

/// Plays a synthesized Windows Phone system sound effect when sound feedback is enabled
/// and an NSH reactive runtime is active. Safe no-op outside a runtime.
pub fn play_sound(sound: WpSound) {
    if !SOUNDS_ENABLED.load(Ordering::Relaxed) {
        return;
    }
    if try_os().is_none() {
        return;
    }
    let volume = volume_for(sound);
    if let Some(cache) = try_global::<SoundCache>() {
        if let Some(existing) = cache.get_untracked().0.borrow().get(&sound).cloned() {
            existing.play(volume, 1.0);
            return;
        }
    }
    let bytes = wav_bytes(sound);
    spawn(async move {
        if !audio_available().await {
            return;
        }
        if let Ok(loaded) = load_sound(bytes).await {
            loaded.play(volume, 1.0);
            if let Some(cache) = try_global::<SoundCache>() {
                cache.get_untracked().0.borrow_mut().insert(sound, loaded);
            }
        }
    });
}

/// Plays the ITU-T DTMF tone for a dialer character (`'0'..='9'`, `'*'`, `'#'`).
pub fn play_dtmf(digit: char) {
    if let Some(sound) = dtmf_sound(digit) {
        play_sound(sound);
    }
}

/// Triggers device haptic feedback when vibration feedback is enabled and an NSH
/// reactive runtime is active. Safe no-op outside a runtime.
pub fn trigger_haptic(kind: WpHaptic) {
    if !VIBRATE_ENABLED.load(Ordering::Relaxed) {
        return;
    }
    if try_os().is_none() {
        return;
    }
    haptic(to_nsh_haptic(kind));
}

/// Runtime Windows Phone sound and haptic feedback module exported to TSX as `WpFeedback`.
#[module]
pub struct WpFeedback;

#[module]
impl WpFeedback {
    /// Plays a synthesized Windows Phone system sound effect.
    pub fn play_sound(sound: WpSound, _cx: &mut ModuleCx) {
        play_sound(sound);
    }

    /// Plays the ITU-T DTMF tone for a dialpad key (`"0"`–`"9"`, `"*"`, `"#"`).
    pub fn play_dtmf(digit: SharedString, _cx: &mut ModuleCx) {
        if let Some(ch) = digit.chars().next() {
            play_dtmf(ch);
        }
    }

    /// Triggers device haptic feedback of the requested kind.
    pub fn haptic(kind: WpHaptic, cx: &mut ModuleCx) {
        if VIBRATE_ENABLED.load(Ordering::Relaxed) {
            cx.haptic(to_nsh_haptic(kind));
        }
    }

    /// Enables or disables global Windows Phone sound and vibration feedback.
    pub fn set_enabled(sounds: bool, vibrate: bool) {
        set_feedback_prefs(sounds, vibrate);
    }

    /// Returns the kebab-case identifiers of all 8 built-in synthesized Windows Phone ringtones.
    pub fn ringtones() -> Vec<SharedString> {
        builtin_ringtones()
            .iter()
            .map(|&s| SharedString::from(ringtone_name(s)))
            .collect()
    }
}

/// Registers [`WpFeedback`] in the `nsh-wpui` native module registry.
#[allow(dead_code)]
pub(crate) fn register(registry: &mut Registry) {
    registry.module::<WpFeedback>();
}

fn to_nsh_haptic(kind: WpHaptic) -> Haptic {
    match kind {
        WpHaptic::Light => Haptic::Impact(HapticImpact::Light),
        WpHaptic::Medium => Haptic::Impact(HapticImpact::Medium),
        WpHaptic::Heavy => Haptic::Impact(HapticImpact::Heavy),
        WpHaptic::Selection => Haptic::Selection,
        WpHaptic::Success => Haptic::Notification(HapticNotification::Success),
        WpHaptic::Warning => Haptic::Notification(HapticNotification::Warning),
        WpHaptic::Error => Haptic::Notification(HapticNotification::Error),
    }
}

fn dtmf_sound(digit: char) -> Option<WpSound> {
    match digit {
        '0' => Some(WpSound::Dtmf0),
        '1' => Some(WpSound::Dtmf1),
        '2' => Some(WpSound::Dtmf2),
        '3' => Some(WpSound::Dtmf3),
        '4' => Some(WpSound::Dtmf4),
        '5' => Some(WpSound::Dtmf5),
        '6' => Some(WpSound::Dtmf6),
        '7' => Some(WpSound::Dtmf7),
        '8' => Some(WpSound::Dtmf8),
        '9' => Some(WpSound::Dtmf9),
        '*' => Some(WpSound::DtmfStar),
        '#' => Some(WpSound::DtmfHash),
        _ => None,
    }
}

fn volume_for(sound: WpSound) -> f32 {
    match sound {
        WpSound::Tap | WpSound::Key => 0.45,
        WpSound::Dtmf0
        | WpSound::Dtmf1
        | WpSound::Dtmf2
        | WpSound::Dtmf3
        | WpSound::Dtmf4
        | WpSound::Dtmf5
        | WpSound::Dtmf6
        | WpSound::Dtmf7
        | WpSound::Dtmf8
        | WpSound::Dtmf9
        | WpSound::DtmfStar
        | WpSound::DtmfHash => 0.55,
        WpSound::Lock | WpSound::Unlock | WpSound::Shutter => 0.65,
        WpSound::Notify
        | WpSound::Error
        | WpSound::Ringtone
        | WpSound::NokiaTune
        | WpSound::LumiaCalling
        | WpSound::Xylophone
        | WpSound::WindowsDing
        | WpSound::Chimes
        | WpSound::Digital
        | WpSound::Beacon
        | WpSound::AlarmClassic => 0.80,
    }
}

fn sound_index(sound: WpSound) -> usize {
    match sound {
        WpSound::Tap => 0,
        WpSound::Key => 1,
        WpSound::Lock => 2,
        WpSound::Unlock => 3,
        WpSound::Shutter => 4,
        WpSound::Notify => 5,
        WpSound::Error => 6,
        WpSound::Dtmf0 => 7,
        WpSound::Dtmf1 => 8,
        WpSound::Dtmf2 => 9,
        WpSound::Dtmf3 => 10,
        WpSound::Dtmf4 => 11,
        WpSound::Dtmf5 => 12,
        WpSound::Dtmf6 => 13,
        WpSound::Dtmf7 => 14,
        WpSound::Dtmf8 => 15,
        WpSound::Dtmf9 => 16,
        WpSound::DtmfStar => 17,
        WpSound::DtmfHash => 18,
        WpSound::Ringtone => 19,
        WpSound::NokiaTune => 20,
        WpSound::LumiaCalling => 21,
        WpSound::Xylophone => 22,
        WpSound::WindowsDing => 23,
        WpSound::Chimes => 24,
        WpSound::Digital => 25,
        WpSound::Beacon => 26,
        WpSound::AlarmClassic => 27,
    }
}

/// Returns the cached PCM WAV bytes for `sound`.
pub(crate) fn wav_bytes(sound: WpSound) -> &'static [u8] {
    WAV_CACHE[sound_index(sound)]
        .get_or_init(|| synthesize_wav(sound))
        .as_slice()
}

fn encode_wav(samples: &[i16]) -> Vec<u8> {
    let data_bytes = (samples.len() * 2) as u32;
    let riff_size = 36 + data_bytes;
    let mut out = Vec::with_capacity(44 + data_bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_size.to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    out.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

fn synthesize_wav(sound: WpSound) -> Vec<u8> {
    let sr = SAMPLE_RATE as f32;
    let samples = match sound {
        WpSound::Tap => synth_click(sr, 0.018, 1250.0, 580.0, 0.75),
        WpSound::Key => synth_click(sr, 0.014, 960.0, 480.0, 0.65),
        WpSound::Lock => synth_sequence(sr, &[(880.0, 0.045, 0.55), (523.25, 0.060, 0.55)]),
        WpSound::Unlock => synth_sequence(sr, &[(523.25, 0.045, 0.55), (880.0, 0.065, 0.60)]),
        WpSound::Shutter => synth_shutter(sr),
        WpSound::Notify => synth_sequence(sr, &[(587.33, 0.110, 0.65), (880.0, 0.160, 0.70)]),
        WpSound::Error => synth_sequence(sr, &[(240.0, 0.085, 0.70), (185.0, 0.120, 0.70)]),
        WpSound::Dtmf0 => synth_dtmf(sr, 941.0, 1336.0),
        WpSound::Dtmf1 => synth_dtmf(sr, 697.0, 1209.0),
        WpSound::Dtmf2 => synth_dtmf(sr, 697.0, 1336.0),
        WpSound::Dtmf3 => synth_dtmf(sr, 697.0, 1477.0),
        WpSound::Dtmf4 => synth_dtmf(sr, 770.0, 1209.0),
        WpSound::Dtmf5 => synth_dtmf(sr, 770.0, 1336.0),
        WpSound::Dtmf6 => synth_dtmf(sr, 770.0, 1477.0),
        WpSound::Dtmf7 => synth_dtmf(sr, 852.0, 1209.0),
        WpSound::Dtmf8 => synth_dtmf(sr, 852.0, 1336.0),
        WpSound::Dtmf9 => synth_dtmf(sr, 852.0, 1477.0),
        WpSound::DtmfStar => synth_dtmf(sr, 941.0, 1209.0),
        WpSound::DtmfHash => synth_dtmf(sr, 941.0, 1477.0),
        WpSound::Ringtone => synth_sequence(
            sr,
            &[
                (523.25, 0.130, 0.65),
                (659.25, 0.130, 0.65),
                (783.99, 0.130, 0.70),
                (1046.50, 0.240, 0.75),
                (783.99, 0.120, 0.60),
                (1046.50, 0.260, 0.75),
            ],
        ),
        WpSound::NokiaTune => synth_melody(
            sr,
            180.0,
            Waveform::Triangle,
            &[
                (Some("E5"), 0.5),
                (Some("D5"), 0.5),
                (Some("F#4"), 1.0),
                (Some("G#4"), 1.0),
                (Some("C#5"), 0.5),
                (Some("B4"), 0.5),
                (Some("D4"), 1.0),
                (Some("E4"), 1.0),
                (Some("B4"), 0.5),
                (Some("A4"), 0.5),
                (Some("C#4"), 1.0),
                (Some("E4"), 1.0),
                (Some("A4"), 3.0),
            ],
            0.72,
        ),
        WpSound::LumiaCalling => synth_melody(
            sr,
            140.0,
            Waveform::Sine,
            &[
                (Some("E5"), 0.5),
                (Some("G5"), 0.5),
                (Some("B5"), 1.0),
                (Some("A5"), 0.5),
                (Some("G5"), 0.5),
                (Some("E5"), 1.0),
                (None, 0.5),
                (Some("D5"), 0.5),
                (Some("E5"), 0.5),
                (Some("G5"), 1.5),
            ],
            0.70,
        ),
        WpSound::Xylophone => synth_melody(
            sr,
            200.0,
            Waveform::Sine,
            &[(Some("C6"), 0.5), (Some("E6"), 0.5), (Some("G6"), 1.0)],
            0.72,
        ),
        WpSound::WindowsDing => synth_melody(
            sr,
            120.0,
            Waveform::Sine,
            &[(Some("G5"), 0.5), (Some("C6"), 1.5)],
            0.72,
        ),
        WpSound::Chimes => synth_melody(
            sr,
            160.0,
            Waveform::Sine,
            &[
                (Some("E6"), 0.5),
                (Some("C6"), 0.5),
                (Some("D6"), 0.5),
                (Some("G5"), 1.5),
                (None, 0.5),
                (Some("G5"), 0.5),
                (Some("D6"), 0.5),
                (Some("E6"), 0.5),
                (Some("C6"), 1.5),
            ],
            0.70,
        ),
        WpSound::Digital => synth_melody(
            sr,
            240.0,
            Waveform::Square,
            &[
                (Some("A5"), 0.5),
                (None, 0.25),
                (Some("A5"), 0.5),
                (None, 0.25),
                (Some("A5"), 0.5),
                (None, 1.0),
            ],
            0.55,
        ),
        WpSound::Beacon => synth_melody(
            sr,
            100.0,
            Waveform::Sine,
            &[(Some("C5"), 0.5), (Some("G5"), 0.5), (Some("C6"), 1.0)],
            0.72,
        ),
        WpSound::AlarmClassic => synth_melody(
            sr,
            300.0,
            Waveform::Square,
            &[
                (Some("C6"), 0.5),
                (None, 0.25),
                (Some("C6"), 0.5),
                (None, 0.25),
                (Some("C6"), 0.5),
                (None, 0.25),
                (Some("C6"), 0.5),
                (None, 1.5),
            ],
            0.55,
        ),
    };
    encode_wav(&samples)
}

#[derive(Clone, Copy)]
enum Waveform {
    Sine,
    Triangle,
    Square,
}

fn note_freq(note: &str) -> f32 {
    let bytes = note.as_bytes();
    if bytes.len() < 2 {
        return 440.0;
    }
    let letter_semi: i32 = match bytes[0] {
        b'C' => -9,
        b'D' => -7,
        b'E' => -5,
        b'F' => -4,
        b'G' => -2,
        b'A' => 0,
        b'B' => 2,
        _ => 0,
    };
    let (accidental, oct_idx) = match bytes[1] {
        b'#' => (1, 2),
        b'b' => (-1, 2),
        _ => (0, 1),
    };
    let octave = bytes
        .get(oct_idx)
        .and_then(|&b| b.is_ascii_digit().then_some((b - b'0') as i32))
        .unwrap_or(4);
    let semitones = (letter_semi + accidental + (octave - 4) * 12) as f32;
    440.0 * 2.0_f32.powf(semitones / 12.0)
}

fn sample_wave(wave: Waveform, freq: f32, t: f32) -> f32 {
    match wave {
        Waveform::Sine => (TAU * freq * t).sin(),
        Waveform::Triangle => {
            let phase = (freq * t).fract();
            4.0 * (phase - 0.5).abs() - 1.0
        }
        Waveform::Square => {
            if (TAU * freq * t).sin() >= 0.0 {
                1.0
            } else {
                -1.0
            }
        }
    }
}

fn synth_melody(
    sr: f32,
    bpm: f32,
    wave: Waveform,
    seq: &[(Option<&str>, f32)],
    amp: f32,
) -> Vec<i16> {
    let beat = 60.0 / bpm.max(1.0);
    let decay_ln = 0.001_f32.ln();
    let mut out = Vec::new();
    for &(note_opt, beats) in seq {
        let dur = (beats * beat).max(0.0);
        let n = (sr * dur).round() as usize;
        let Some(name) = note_opt else {
            out.resize(out.len() + n, 0);
            continue;
        };
        let freq = note_freq(name);
        let attack_sec = 0.010_f32.min(dur * 0.5);
        let release_end = (dur * 0.95).max(attack_sec + 0.001);
        for i in 0..n {
            let t = i as f32 / sr;
            let env = if t < attack_sec {
                if attack_sec > 0.0 {
                    t / attack_sec
                } else {
                    1.0
                }
            } else if t < release_end {
                let frac = (t - attack_sec) / (release_end - attack_sec);
                (decay_ln * frac).exp()
            } else {
                0.0
            };
            out.push(to_i16(sample_wave(wave, freq, t) * env * amp));
        }
    }
    out
}

fn to_i16(x: f32) -> i16 {
    (x.clamp(-1.0, 1.0) * i16::MAX as f32) as i16
}

fn synth_click(sr: f32, dur: f32, f_start: f32, f_end: f32, amp: f32) -> Vec<i16> {
    let n = (sr * dur) as usize;
    let mut phase = 0.0f32;
    (0..n)
        .map(|i| {
            let t = i as f32 / n.max(1) as f32;
            let freq = f_start + (f_end - f_start) * t;
            phase += TAU * freq / sr;
            let env = (1.0 - t).powi(3);
            to_i16(phase.sin() * env * amp)
        })
        .collect()
}

fn synth_shutter(sr: f32) -> Vec<i16> {
    let dur = 0.08_f32;
    let n = (sr * dur).round() as usize;
    let mut rng: u32 = 0x9E37_79B9;
    (0..n)
        .map(|i| {
            let t = i as f32 / sr;
            rng ^= rng << 13;
            rng ^= rng >> 17;
            rng ^= rng << 5;
            let white = ((rng >> 8) as f32 / ((1u32 << 24) as f32)) * 2.0 - 1.0;
            let env = (1.0 - (t / dur).min(1.0)).powi(2);
            to_i16(white * env * 0.72)
        })
        .collect()
}

fn synth_dtmf(sr: f32, f1: f32, f2: f32) -> Vec<i16> {
    let n = (sr * 0.095) as usize;
    let fade = (sr * 0.005) as usize;
    (0..n)
        .map(|i| {
            let t = i as f32 / sr;
            let env = if i < fade {
                i as f32 / fade.max(1) as f32
            } else if i > n.saturating_sub(fade) {
                (n - i) as f32 / fade.max(1) as f32
            } else {
                1.0
            };
            let s = 0.5 * ((TAU * f1 * t).sin() + (TAU * f2 * t).sin());
            to_i16(s * env * 0.65)
        })
        .collect()
}

fn synth_sequence(sr: f32, notes: &[(f32, f32, f32)]) -> Vec<i16> {
    let mut out = Vec::new();
    for &(freq, dur, amp) in notes {
        let n = (sr * dur) as usize;
        let attack = ((sr * 0.006) as usize).max(1);
        for i in 0..n {
            let t = i as f32 / sr;
            let pos = i as f32 / n.max(1) as f32;
            let env = if i < attack {
                i as f32 / attack as f32
            } else {
                (1.0 - pos).powf(1.4)
            };
            let fundamental = (TAU * freq * t).sin();
            let overtone = 0.22 * (TAU * freq * 2.0 * t).sin();
            out.push(to_i16((fundamental + overtone) * env * amp * 0.8));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_buffers_have_valid_riff_headers_and_pcm_data() {
        let all = [
            WpSound::Tap,
            WpSound::Key,
            WpSound::Lock,
            WpSound::Unlock,
            WpSound::Shutter,
            WpSound::Notify,
            WpSound::Error,
            WpSound::Dtmf0,
            WpSound::Dtmf1,
            WpSound::Dtmf2,
            WpSound::Dtmf3,
            WpSound::Dtmf4,
            WpSound::Dtmf5,
            WpSound::Dtmf6,
            WpSound::Dtmf7,
            WpSound::Dtmf8,
            WpSound::Dtmf9,
            WpSound::DtmfStar,
            WpSound::DtmfHash,
            WpSound::Ringtone,
            WpSound::NokiaTune,
            WpSound::LumiaCalling,
            WpSound::Xylophone,
            WpSound::WindowsDing,
            WpSound::Chimes,
            WpSound::Digital,
            WpSound::Beacon,
            WpSound::AlarmClassic,
        ];
        assert_eq!(all.len(), 28);
        for sound in all {
            let bytes = wav_bytes(sound);
            assert!(bytes.len() > 44, "WAV too short for {sound:?}");
            assert_eq!(&bytes[0..4], b"RIFF");
            assert_eq!(&bytes[8..16], b"WAVEfmt ");
            assert_eq!(&bytes[36..40], b"data");
            let riff_len = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
            assert_eq!(riff_len + 8, bytes.len());
            let sample_rate = u32::from_le_bytes(bytes[24..28].try_into().unwrap());
            assert_eq!(sample_rate, SAMPLE_RATE);
        }

        // Shutter should synthesize ~80ms deterministic white-noise burst.
        let shutter = wav_bytes(WpSound::Shutter);
        let expected_samples = (SAMPLE_RATE as f32 * 0.08).round() as usize;
        assert_eq!(shutter.len(), 44 + expected_samples * 2);
        let has_nonzero = shutter[44..]
            .chunks_exact(2)
            .any(|c| i16::from_le_bytes([c[0], c[1]]) != 0);
        assert!(has_nonzero, "shutter WAV should contain non-zero samples");
    }

    #[test]
    fn builtin_ringtones_lists_all_eight_classic_melodies() {
        let ringtones = builtin_ringtones();
        assert_eq!(ringtones.len(), 8);
        let unique: std::collections::HashSet<_> = ringtones.iter().copied().collect();
        assert_eq!(unique.len(), 8);
        assert_eq!(ringtones[0], WpSound::NokiaTune);
        assert_eq!(ringtones[7], WpSound::AlarmClassic);

        let tsx_names = WpFeedback::ringtones();
        assert_eq!(tsx_names.len(), 8);
        assert_eq!(tsx_names[0].as_ref(), "nokia-tune");
        assert_eq!(tsx_names[7].as_ref(), "alarm-classic");
    }

    #[test]
    fn feedback_safe_outside_runtime_and_prefs_toggle() {
        let prev = feedback_prefs();
        set_feedback_prefs(false, false);
        assert_eq!(feedback_prefs(), (false, false));

        set_feedback_prefs(true, true);
        assert_eq!(feedback_prefs(), (true, true));

        // Must never panic when invoked outside an active NSH engine runtime.
        play_sound(WpSound::Tap);
        play_dtmf('5');
        play_dtmf('*');
        play_dtmf('#');
        play_dtmf('?');
        trigger_haptic(WpHaptic::Selection);
        trigger_haptic(WpHaptic::Success);

        set_feedback_prefs(prev.0, prev.1);
    }
}
