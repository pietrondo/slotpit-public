//! The race camera: one system that frames the menu, the garage and the three race modes.

use bevy::prelude::*;

use crate::car::{CarPhysics, DeslotedState, DistanceOnTrack, PlayerCar};
use crate::track::TrackSpline;
use crate::{CameraMode, GameState, MainCamera, MenuPage};

/// Smoothly updates the 3D camera based on the selected `CameraMode` and `GameState`.
pub(crate) fn camera_follow_system(
    time: Res<Time>,
    state: Res<State<GameState>>,
    camera_mode: Res<CameraMode>,
    page: Res<MenuPage>,
    track: Res<TrackSpline>,
    mut cam_q: Query<&mut Transform, (With<MainCamera>, Without<PlayerCar>)>,
    player_q: Query<(&Transform, &CarPhysics, &DistanceOnTrack, &DeslotedState), With<PlayerCar>>,
) {
    let Ok(mut cam_tf) = cam_q.single_mut() else {
        return;
    };

    let dt = time.delta_secs();
    if *state.get() == GameState::SetupMenu {
        // On the car page the empty middle column is where the showroom lives, so the
        // camera moves in on the turntable instead of orbiting the whole studio.
        if *page == MenuPage::Car {
            let target_pos = Vec3::new(1.95, 1.05, 2.35);
            cam_tf.translation = cam_tf.translation.lerp(target_pos, (dt * 6.0).min(1.0));
            cam_tf.look_at(Vec3::new(0.0, 0.55, 0.0), Vec3::Y);
            return;
        }
        let t = time.elapsed_secs() * 0.25;
        let target_pos = Vec3::new(t.cos() * 34.0, 22.0, t.sin() * 34.0);
        cam_tf.translation = cam_tf.translation.lerp(target_pos, (dt * 2.0).min(1.0));
        cam_tf.look_at(Vec3::ZERO, Vec3::Y);
        return;
    }

    if *state.get() == GameState::Garage {
        // Low hero three-quarter shot; the car itself is what spins.
        let target = Vec3::new(1.95, 1.05, 2.35);
        cam_tf.translation = cam_tf.translation.lerp(target, (dt * 3.0).min(1.0));
        cam_tf.look_at(Vec3::new(0.0, 0.55, 0.0), Vec3::Y);
        return;
    }

    let Ok((p_tf, p_phys, p_dist, p_deslot)) = player_q.single() else {
        return;
    };

    let (_, bead) = track.sample_at_distance(p_dist.distance);

    let (desired_pos, look_target) = match *camera_mode {
        CameraMode::Chase => {
            let forward = if p_deslot.is_desloted {
                bead.tangent
            } else {
                p_tf.forward().as_vec3()
            };
            let speed_zoom = (p_phys.speed / 30.0) * 1.6;
            let pos = p_tf.translation - forward * (6.2 + speed_zoom) + Vec3::Y * 3.1;
            let look = p_tf.translation + forward * 3.2 + Vec3::Y * 0.4;
            (pos, look)
        }
        CameraMode::Helicopter => {
            let pos = p_tf.translation + Vec3::new(0.0, 15.0, 13.0);
            let look = p_tf.translation + bead.tangent * 2.0;
            (pos, look)
        }
        CameraMode::Cockpit => {
            let forward = if p_deslot.is_desloted {
                bead.tangent
            } else {
                p_tf.forward().as_vec3()
            };
            let eye = p_tf.translation + Vec3::Y * 0.46 + forward * 0.06;
            let look = eye + forward * 14.0 + Vec3::Y * 0.10;
            (eye, look)
        }
        CameraMode::TrackOverview => (Vec3::new(0.0, 34.0, 42.0), Vec3::new(0.0, 1.0, 0.0)),
    };

    // Cockpit must sit on the car: any smoothing reads as the seat sliding around.
    let smooth = if matches!(*camera_mode, CameraMode::Cockpit) {
        1.0
    } else {
        (dt * 6.5).min(1.0)
    };
    cam_tf.translation = cam_tf.translation.lerp(desired_pos, smooth);
    let desired_rot = Transform::from_translation(cam_tf.translation)
        .looking_at(look_target, Vec3::Y)
        .rotation;
    cam_tf.rotation = cam_tf.rotation.slerp(desired_rot, smooth);
}
