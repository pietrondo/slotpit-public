//! Video settings that survive a restart: window mode, resolution, vsync and MSAA.
//!
//! They are read before the window is created, so the game opens at the size the
//! player chose instead of flashing a default and resizing a frame later.

use bevy::post_process::bloom::{Bloom, BloomPrefilter};
use bevy::prelude::*;
use bevy::camera::Hdr;
use bevy::window::{PresentMode, PrimaryWindow, WindowMode};

use crate::app_data_dir;

/// Common windowed sizes. 16:9 plus one 16:10 and one 21:9 so laptops are covered.
pub const RESOLUTIONS: [(u32, u32); 7] = [
    (1280, 720),
    (1600, 900),
    (1920, 1080),
    (2560, 1440),
    (3440, 1440),
    (1280, 800),
    (3840, 2160),
];

#[derive(Resource, Clone, PartialEq, Debug)]
pub struct VideoSettings {
    pub fullscreen: bool,
    pub width: u32,
    pub height: u32,
    pub vsync: bool,
    /// Multisample count: 0, 2 or 4.
    pub msaa: u8,
    /// Cast the key light's shadow map. Off is the cheap path on integrated GPUs.
    pub shadows: bool,
    /// HDR + bloom: the neon rails and LED strips glow.
    pub bloom: bool,
}

impl Default for VideoSettings {
    fn default() -> Self {
        Self {
            fullscreen: false,
            width: 1600,
            height: 900,
            vsync: true,
            msaa: 4,
            shadows: true,
            bloom: true,
        }
    }
}

fn settings_path() -> std::path::PathBuf {
    app_data_dir().join("video.txt")
}

impl VideoSettings {
    pub fn load() -> Self {
        Self::load_from(&settings_path())
    }

    fn load_from(path: &std::path::Path) -> Self {
        let mut out = Self::default();
        let Ok(text) = std::fs::read_to_string(path) else {
            return out;
        };
        for line in text.lines() {
            let mut parts = line.split_whitespace();
            match (parts.next(), parts.next()) {
                (Some("fullscreen"), Some(v)) => out.fullscreen = v == "1",
                (Some("width"), Some(v)) => {
                    if let Ok(n) = v.parse() {
                        out.width = n
                    }
                }
                (Some("height"), Some(v)) => {
                    if let Ok(n) = v.parse() {
                        out.height = n
                    }
                }
                (Some("vsync"), Some(v)) => out.vsync = v == "1",
                (Some("msaa"), Some(v)) => out.msaa = v.parse().unwrap_or(4),
                (Some("shadows"), Some(v)) => out.shadows = v == "1",
                (Some("bloom"), Some(v)) => out.bloom = v == "1",
                _ => {}
            }
        }
        out
    }

    pub fn save(&self) {
        self.save_to(&settings_path())
    }

    fn save_to(&self, path: &std::path::Path) {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let text = format!(
            "fullscreen {}\nwidth {}\nheight {}\nvsync {}\nmsaa {}\nshadows {}\nbloom {}\n",
            self.fullscreen as u8,
            self.width,
            self.height,
            self.vsync as u8,
            self.msaa,
            self.shadows as u8,
            self.bloom as u8
        );
        crate::storage::write_atomic(path, text.as_bytes());
    }

    pub fn msaa_mode(&self) -> Msaa {
        match self.msaa {
            0 => Msaa::Off,
            2 => Msaa::Sample2,
            _ => Msaa::Sample4,
        }
    }

    /// Bloom is subtle by default: raise the threshold so only real light sources
    /// (neon strips, LEDs, headlights) glow, and the purple asphalt stays crisp.
    pub fn bloom_mode(&self) -> Bloom {
        if self.bloom {
            Bloom {
                intensity: 0.32,
                low_frequency_boost: 0.62,
                prefilter: BloomPrefilter {
                    threshold: 0.68,
                    threshold_softness: 0.6,
                },
                ..Bloom::NATURAL
            }
        } else {
            Bloom {
                intensity: 0.0,
                ..Bloom::NATURAL
            }
        }
    }

    pub fn window_mode(&self) -> WindowMode {
        if self.fullscreen {
            WindowMode::BorderlessFullscreen(bevy::window::MonitorSelection::Primary)
        } else {
            WindowMode::Windowed
        }
    }
}

/// Pushes the settings into the window and the cameras when they change.
pub fn apply_video_settings_system(
    settings: Res<VideoSettings>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut cameras: Query<&mut Msaa>,
) {
    // Only on change: forcing the size every frame fights the player resizing the window.
    if !settings.is_changed() {
        return;
    }

    if let Ok(mut window) = windows.single_mut() {
        let mode = settings.window_mode();
        if window.mode != mode {
            window.mode = mode;
        }
        if !settings.fullscreen {
            let current = window.resolution.size();
            let wanted = Vec2::new(settings.width as f32, settings.height as f32);
            if (current - wanted).length() > 1.0 {
                window.resolution.set(settings.width as f32, settings.height as f32);
            }
        }
        let present = if settings.vsync {
            PresentMode::AutoVsync
        } else {
            PresentMode::AutoNoVsync
        };
        if window.present_mode != present {
            window.present_mode = present;
        }
    }

    let want = settings.msaa_mode();
    for mut msaa in &mut cameras {
        if *msaa != want {
            *msaa = want;
        }
    }
}

/// HDR is a marker component: without it the bloom pass silently does nothing.
pub fn apply_bloom_system(
    settings: Res<VideoSettings>,
    mut commands: Commands,
    cams: Query<(Entity, Has<Hdr>, &Bloom), With<crate::MainCamera>>,
) {
    if !settings.is_changed() {
        return;
    }
    for (entity, has_hdr, bloom) in &cams {
        if settings.bloom && !has_hdr {
            commands.entity(entity).insert((Hdr, settings.bloom_mode()));
        } else if !settings.bloom && has_hdr {
            commands.entity(entity).remove::<Hdr>();
            commands.entity(entity).insert(settings.bloom_mode());
        } else if bloom.intensity != settings.bloom_mode().intensity {
            commands.entity(entity).insert(settings.bloom_mode());
        }
    }
}

/// Turns the key light's shadow map on or off without touching the fill lights.
pub fn apply_shadows_system(
    settings: Res<VideoSettings>,
    mut lights: Query<&mut DirectionalLight, With<crate::world::KeyLight>>,
) {
    if !settings.is_changed() {
        return;
    }
    for mut light in &mut lights {
        if light.shadow_maps_enabled != settings.shadows {
            light.shadow_maps_enabled = settings.shadows;
        }
    }
}

/// F11 or Alt+Enter toggles fullscreen from anywhere, like every other game.
pub fn video_hotkeys_system(
    keys: Res<ButtonInput<KeyCode>>,
    mut settings: ResMut<VideoSettings>,
) {
    let alt_enter = keys.just_pressed(KeyCode::Enter)
        && (keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight));
    if keys.just_pressed(KeyCode::F11) || alt_enter {
        settings.fullscreen = !settings.fullscreen;
        settings.save();
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::field_reassign_with_default)]
    use super::*;

    #[test]
    fn settings_survive_a_round_trip() {
        let dir = std::env::temp_dir().join("slotpit-video-test");
        let path = dir.join("video.txt");
        let mut settings = VideoSettings::default();
        settings.fullscreen = true;
        settings.width = 2560;
        settings.height = 1440;
        settings.vsync = false;
        settings.msaa = 2;

        settings.save_to(&path);
        let loaded = VideoSettings::load_from(&path);

        assert_eq!(loaded, settings);
        assert!(loaded.fullscreen);
        assert_eq!(loaded.width, 2560);
        assert_eq!(loaded.height, 1440);
        assert!(!loaded.vsync);
        assert_eq!(loaded.msaa, 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_file_falls_back_to_defaults() {
        let loaded = VideoSettings::load_from(std::path::Path::new("does-not-exist.txt"));
        assert_eq!(loaded, VideoSettings::default());
        assert!(!loaded.fullscreen);
    }

    #[test]
    fn msaa_and_window_mode_follow_the_setting() {
        let mut s = VideoSettings::default();
        assert!(matches!(s.msaa_mode(), Msaa::Sample4));
        s.msaa = 0;
        assert!(matches!(s.msaa_mode(), Msaa::Off));
        s.msaa = 2;
        assert!(matches!(s.msaa_mode(), Msaa::Sample2));

        s.fullscreen = true;
        assert!(matches!(
            s.window_mode(),
            WindowMode::BorderlessFullscreen(_)
        ));
        s.fullscreen = false;
        assert!(matches!(s.window_mode(), WindowMode::Windowed));
    }
}
