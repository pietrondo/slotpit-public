//! Control points for every circuit: layout data kept apart from the menu metadata.

use bevy::prelude::*;

use super::TrackPreset;
use crate::track::append_vertical_loop;

impl TrackPreset {
    pub(crate) fn control_points(self) -> Vec<Vec3> {
        match self {
            TrackPreset::FigureEightOverpass => vec![
                Vec3::new(9.0, 0.35, 11.0),
                Vec3::new(21.0, 0.5, 14.0),
                Vec3::new(29.0, 1.0, 6.0),
                Vec3::new(27.0, 1.7, -6.0),
                Vec3::new(15.0, 2.5, -8.0),
                Vec3::new(0.0, 3.1, 0.0), // Upper bridge crossing
                Vec3::new(-15.0, 2.5, 8.0),
                Vec3::new(-27.0, 1.7, 6.0),
                Vec3::new(-29.0, 1.0, -6.0),
                Vec3::new(-21.0, 0.5, -14.0),
                Vec3::new(-9.0, 0.35, -11.0),
                Vec3::new(0.0, 0.35, 0.0), // Lower tunnel pass
            ],
            TrackPreset::TechnicalGrandPrix => vec![
                Vec3::new(-10.0, 0.35, 18.0),
                Vec3::new(6.0, 0.35, 18.0),
                Vec3::new(20.0, 0.6, 15.0),
                Vec3::new(28.0, 1.2, 5.0),
                Vec3::new(25.0, 1.6, -7.0),
                Vec3::new(16.0, 1.3, -15.0),
                Vec3::new(6.0, 0.7, -22.0),
                Vec3::new(-6.0, 0.4, -22.0),
                Vec3::new(-17.0, 0.9, -17.0),
                Vec3::new(-26.0, 1.3, -9.0),
                Vec3::new(-28.0, 0.8, 4.0),
                Vec3::new(-21.0, 0.4, 14.0),
            ],
            TrackPreset::HighSpeedOval => vec![
                Vec3::new(-11.0, 0.4, 15.5),
                Vec3::new(0.0, 0.4, 15.5),
                Vec3::new(11.0, 0.4, 15.5),
                Vec3::new(21.0, 1.1, 11.2),
                Vec3::new(25.5, 1.75, 0.0),
                Vec3::new(21.0, 1.1, -11.2),
                Vec3::new(11.0, 0.4, -15.5),
                Vec3::new(0.0, 0.4, -15.5),
                Vec3::new(-11.0, 0.4, -15.5),
                Vec3::new(-21.0, 1.1, -11.2),
                Vec3::new(-25.5, 1.75, 0.0),
                Vec3::new(-21.0, 1.1, 11.2),
            ],
            TrackPreset::NeonHarborStreet => vec![
                Vec3::new(-14.0, 0.35, 16.0),
                Vec3::new(0.0, 0.35, 16.0),
                Vec3::new(15.0, 0.45, 15.5),
                Vec3::new(25.0, 1.1, 9.0),
                Vec3::new(24.0, 1.9, -2.0),
                Vec3::new(14.0, 2.2, -7.0),
                Vec3::new(4.0, 1.6, -4.0),
                Vec3::new(-5.0, 0.9, -11.0),
                Vec3::new(-4.0, 0.4, -20.0),
                Vec3::new(-16.0, 0.4, -20.0),
                Vec3::new(-26.0, 0.8, -11.0),
                Vec3::new(-25.0, 0.6, 5.0),
            ],
            TrackPreset::AlpineMountainPass => vec![
                Vec3::new(-12.0, 0.35, 17.0),
                Vec3::new(6.0, 0.5, 17.0),
                Vec3::new(21.0, 1.3, 13.0),
                Vec3::new(27.0, 2.4, 2.0),
                Vec3::new(19.0, 3.3, -9.0),
                Vec3::new(6.0, 3.6, -15.0),
                Vec3::new(-7.0, 3.0, -9.0),
                Vec3::new(-16.0, 2.1, -17.0),
                Vec3::new(-26.0, 1.2, -11.0),
                Vec3::new(-27.0, 0.6, 3.0),
                Vec3::new(-21.0, 0.4, 13.0),
            ],
            TrackPreset::ArdennesEnduranceGp => vec![
                Vec3::new(-14.0, 0.5, 17.0),
                Vec3::new(2.0, 0.30, 17.0),
                Vec3::new(15.0, 1.6, 13.0),
                Vec3::new(26.0, 2.9, 6.0),
                Vec3::new(27.0, 2.7, -8.0),
                Vec3::new(17.0, 2.1, -18.0),
                Vec3::new(3.0, 1.3, -21.0),
                Vec3::new(-11.0, 0.7, -18.0),
                Vec3::new(-23.0, 0.5, -12.0),
                Vec3::new(-28.0, 0.8, 0.0),
                Vec3::new(-24.0, 0.6, 11.0),
            ],
            TrackPreset::CoastalHairpin => vec![
                Vec3::new(-14.0, 0.35, 17.0),
                Vec3::new(2.0, 0.35, 18.0),
                Vec3::new(16.0, 0.5, 15.0),
                Vec3::new(25.0, 1.0, 6.0),
                Vec3::new(24.0, 1.6, -5.0),
                Vec3::new(14.0, 1.9, -12.0),
                Vec3::new(3.0, 1.4, -10.0),
                Vec3::new(-3.0, 1.0, -16.0),
                Vec3::new(-12.0, 0.6, -15.0),
                Vec3::new(-20.0, 0.5, -22.0),
                Vec3::new(-28.0, 0.8, -12.0),
                Vec3::new(-26.0, 0.5, 3.0),
            ],
            TrackPreset::DesertLoop => vec![
                Vec3::new(-28.0, 0.4, 8.0),
                Vec3::new(-20.0, 0.4, 18.0),
                Vec3::new(0.0, 0.3, 20.0),
                Vec3::new(20.0, 0.5, 18.0),
                Vec3::new(29.0, 0.9, 6.0),
                Vec3::new(28.0, 1.3, -8.0),
                Vec3::new(18.0, 1.0, -18.0),
                Vec3::new(4.0, 0.6, -20.0),
                Vec3::new(-10.0, 0.5, -18.0),
                Vec3::new(-22.0, 0.7, -10.0),
                Vec3::new(-29.0, 0.5, 0.0),
            ],
            TrackPreset::NightCitySprint => vec![
                Vec3::new(-20.0, 0.4, 18.0),
                Vec3::new(-6.0, 0.4, 20.0),
                Vec3::new(8.0, 0.6, 18.0),
                Vec3::new(18.0, 0.9, 12.0),
                Vec3::new(14.0, 1.2, 4.0),
                Vec3::new(22.0, 1.4, -2.0),
                Vec3::new(27.0, 1.0, -10.0),
                Vec3::new(18.0, 0.7, -16.0),
                Vec3::new(8.0, 0.5, -12.0),
                Vec3::new(2.0, 0.8, -18.0),
                Vec3::new(-8.0, 0.6, -22.0),
                Vec3::new(-20.0, 0.5, -18.0),
                Vec3::new(-27.0, 0.8, -8.0),
                Vec3::new(-24.0, 0.5, 6.0),
            ],
            TrackPreset::CorkscrewRidge => vec![
                Vec3::new(-24.0, 0.4, 16.0),
                Vec3::new(-8.0, 0.5, 18.0),
                Vec3::new(8.0, 1.2, 16.0),
                Vec3::new(20.0, 2.6, 10.0),
                Vec3::new(24.0, 4.2, 0.0),
                Vec3::new(18.0, 5.2, -8.0),
                Vec3::new(8.0, 5.8, -12.0),
                Vec3::new(-2.0, 5.4, -8.0),
                Vec3::new(-10.0, 4.2, -14.0),
                Vec3::new(-20.0, 2.8, -20.0),
                Vec3::new(-28.0, 1.2, -14.0),
                Vec3::new(-28.0, 0.5, -2.0),
            ],
            TrackPreset::BlindHairpin => vec![
                Vec3::new(-26.0, 0.4, 14.0),
                Vec3::new(-12.0, 0.4, 17.0),
                Vec3::new(4.0, 0.5, 18.0),
                Vec3::new(18.0, 0.9, 14.0),
                Vec3::new(26.0, 1.4, 6.0),
                Vec3::new(22.0, 1.8, -4.0),
                Vec3::new(12.0, 1.6, -8.0),
                Vec3::new(4.0, 1.3, -14.0),
                Vec3::new(12.0, 1.0, -20.0),
                Vec3::new(4.0, 0.7, -24.0),
                Vec3::new(-12.0, 0.5, -20.0),
                Vec3::new(-24.0, 0.6, -8.0),
            ],
            TrackPreset::TwinLoop => vec![
                Vec3::new(-22.0, 0.4, 18.0),
                Vec3::new(-6.0, 0.4, 19.0),
                Vec3::new(10.0, 0.8, 16.0),
                Vec3::new(22.0, 1.6, 8.0),
                Vec3::new(20.0, 2.4, -2.0),
                Vec3::new(10.0, 2.0, -8.0),
                Vec3::new(0.0, 1.4, -2.0),
                Vec3::new(-10.0, 1.0, 4.0),
                Vec3::new(-20.0, 1.6, 0.0),
                Vec3::new(-24.0, 2.2, -10.0),
                Vec3::new(-14.0, 1.6, -18.0),
                Vec3::new(0.0, 0.8, -20.0),
                Vec3::new(14.0, 1.2, -16.0),
                Vec3::new(24.0, 0.6, -8.0),
            ],
            TrackPreset::VertigoLoop => {
                let mut pts = vec![
                    Vec3::new(-26.0, 0.4, 14.0),
                    Vec3::new(-16.0, 0.4, 17.0),
                    Vec3::new(-8.0, 0.4, 17.0),
                ];
                // Wide loops: a 8 m radius keeps the entry around 0.125 curvature, which a
                // slot car can hold at ~24 m/s instead of dropping it to 19 m/s.
                // Lead-in/out points match the loop's 2.4 m spacing so Catmull-Rom keeps
                // the circle's curvature (0.125) instead of spiking at the join.
                pts.push(Vec3::new(-4.4, 0.4, 17.0));
                append_vertical_loop(&mut pts, Vec3::new(-2.0, 0.4, 17.0), 8.0, 20);
                pts.push(Vec3::new(-2.0, 0.42, 17.0));
                pts.push(Vec3::new(3.0, 0.4, 17.0));
                pts.push(Vec3::new(13.6, 0.4, 17.0));
                append_vertical_loop(&mut pts, Vec3::new(16.0, 0.4, 17.0), 7.4, 20);
                pts.push(Vec3::new(16.0, 0.42, 17.0));
                pts.push(Vec3::new(21.0, 0.45, 16.5));
                pts.extend_from_slice(&[
                    Vec3::new(24.0, 0.6, 13.0),
                    Vec3::new(28.0, 0.8, 8.0),
                    Vec3::new(29.0, 1.0, 3.0),
                    Vec3::new(25.0, 1.3, -7.0),
                    Vec3::new(16.0, 1.0, -12.0),
                    Vec3::new(7.0, 1.5, -20.0),
                    Vec3::new(-6.0, 0.9, -18.0),
                    Vec3::new(-16.0, 1.2, -22.0),
                    Vec3::new(-24.0, 0.8, -14.0),
                    Vec3::new(-28.0, 0.5, -3.0),
                    Vec3::new(-28.4, 0.5, 6.0),
                    Vec3::new(-27.6, 0.45, 11.5),
                ]);
                pts
            }
            TrackPreset::SunsetStrip => vec![
                Vec3::new(-30.0, 0.4, 8.0),
                Vec3::new(-10.0, 0.4, 9.0),
                Vec3::new(10.0, 0.6, 8.0),
                Vec3::new(28.0, 1.0, 4.0),
                Vec3::new(32.0, 1.4, -6.0),
                Vec3::new(24.0, 1.2, -14.0),
                Vec3::new(10.0, 0.8, -15.0),
                Vec3::new(-2.0, 0.6, -10.0),
                Vec3::new(-14.0, 1.0, -14.0),
                Vec3::new(-26.0, 0.7, -8.0),
                Vec3::new(-32.0, 0.5, 2.0),
            ],
            TrackPreset::GridZero => vec![
                Vec3::new(-26.0, 0.4, 10.0),
                Vec3::new(-16.0, 1.2, 15.0),
                Vec3::new(-6.0, 2.2, 12.0),
                Vec3::new(2.0, 2.6, 5.0),
                Vec3::new(8.0, 1.0, -2.0),
                Vec3::new(16.0, 0.6, -10.0),
                Vec3::new(8.0, 1.4, -18.0),
                Vec3::new(-2.0, 1.0, -16.0),
                Vec3::new(-12.0, 1.6, -20.0),
                Vec3::new(-22.0, 0.8, -12.0),
                Vec3::new(-28.0, 0.5, -2.0),
            ],
            TrackPreset::NeonSunset => vec![
                Vec3::new(-30.0, 0.4, 10.0),
                Vec3::new(-14.0, 0.5, 14.0),
                Vec3::new(2.0, 0.8, 13.0),
                Vec3::new(16.0, 1.4, 10.0),
                Vec3::new(28.0, 2.0, 3.0),
                Vec3::new(32.0, 2.4, -6.0),
                Vec3::new(24.0, 2.0, -14.0),
                Vec3::new(10.0, 1.4, -16.0),
                Vec3::new(-2.0, 1.0, -12.0),
                Vec3::new(-14.0, 1.6, -16.0),
                Vec3::new(-26.0, 1.0, -10.0),
                Vec3::new(-32.0, 0.6, -2.0),
                Vec3::new(-33.0, 0.5, 5.0),
            ],
            TrackPreset::VaporwaveBay => vec![
                Vec3::new(-30.0, 0.4, 12.0),
                Vec3::new(-16.0, 0.5, 15.0),
                Vec3::new(0.0, 0.6, 15.0),
                Vec3::new(14.0, 1.0, 12.0),
                Vec3::new(26.0, 1.6, 4.0),
                Vec3::new(28.0, 1.8, -6.0),
                Vec3::new(20.0, 1.4, -13.0),
                Vec3::new(8.0, 1.0, -14.0),
                Vec3::new(-2.0, 1.6, -20.0),
                Vec3::new(-14.0, 1.0, -16.0),
                Vec3::new(-24.0, 0.8, -10.0),
                Vec3::new(-30.0, 0.6, -2.0),
                Vec3::new(-31.0, 0.5, 5.0),
            ],
            TrackPreset::TempleOfSpeed => vec![
                Vec3::new(-30.0, 0.4, 6.0),
                Vec3::new(-16.0, 0.4, 7.0),
                Vec3::new(-6.0, 0.4, 11.0),
                Vec3::new(0.0, 0.4, 4.0),
                Vec3::new(6.0, 0.4, 9.0),
                Vec3::new(18.0, 0.4, 7.0),
                Vec3::new(30.0, 0.8, 4.0),
                Vec3::new(33.0, 1.3, -4.0),
                Vec3::new(28.0, 0.9, -11.0),
                Vec3::new(14.0, 0.6, -12.0),
                Vec3::new(2.0, 0.5, -10.0),
                Vec3::new(-10.0, 0.5, -12.0),
                Vec3::new(-22.0, 0.6, -10.0),
                Vec3::new(-30.0, 0.9, -4.0),
                Vec3::new(-33.0, 1.0, 3.0),
            ],
            TrackPreset::CraterRim => vec![
                Vec3::new(-26.0, 0.4, 8.0),
                Vec3::new(-16.0, 1.8, 14.0),
                Vec3::new(-6.0, 2.8, 12.0),
                Vec3::new(0.0, 3.0, 6.0),
                Vec3::new(4.0, 0.6, 0.0),
                Vec3::new(12.0, 0.4, -6.0),
                Vec3::new(18.0, 1.0, -14.0),
                Vec3::new(10.0, 1.6, -20.0),
                Vec3::new(-2.0, 1.2, -19.0),
                Vec3::new(-14.0, 0.7, -14.0),
                Vec3::new(-22.0, 0.5, -6.0),
                Vec3::new(-27.0, 0.4, 2.0),
            ],
            TrackPreset::CanyonJump => vec![
                Vec3::new(-26.0, 0.4, 11.0),
                Vec3::new(-14.0, 0.4, 16.0),
                Vec3::new(-7.0, 2.4, 16.0),
                Vec3::new(-3.0, 2.9, 16.0),
                Vec3::new(1.0, 0.4, 16.0),
                Vec3::new(7.0, 0.4, 16.0),
                Vec3::new(13.0, 2.4, 16.0),
                Vec3::new(17.0, 3.0, 16.0),
                Vec3::new(21.0, 0.3, 16.0),
                Vec3::new(23.0, 0.4, 16.0),
                Vec3::new(27.0, 0.8, 11.0),
                Vec3::new(29.0, 1.2, 0.0),
                Vec3::new(23.0, 1.5, -9.0),
                Vec3::new(12.0, 1.0, -13.0),
                Vec3::new(2.0, 1.4, -20.0),
                Vec3::new(-9.0, 0.8, -18.0),
                Vec3::new(-19.0, 1.3, -21.0),
                Vec3::new(-26.0, 0.9, -12.0),
                Vec3::new(-29.0, 0.5, 0.0),
                Vec3::new(-28.0, 0.6, 9.0),
            ],
            TrackPreset::ChromeSpeedway => vec![
                Vec3::new(-34.0, 0.4, -6.0),
                Vec3::new(-26.0, 0.6, 6.0),
                Vec3::new(-12.0, 0.7, 12.0),
                Vec3::new(4.0, 0.7, 13.0),
                Vec3::new(20.0, 0.6, 11.0),
                Vec3::new(30.0, 0.5, 4.0),
                Vec3::new(32.0, 0.4, -6.0),
                Vec3::new(26.0, 0.4, -14.0),
                Vec3::new(12.0, 0.5, -17.0),
                Vec3::new(-4.0, 0.6, -17.0),
                Vec3::new(-20.0, 0.5, -14.0),
                Vec3::new(-30.0, 0.4, -11.0),
            ],
            TrackPreset::NeonCauseway => vec![
                Vec3::new(-30.0, 0.3, 8.0),
                Vec3::new(-20.0, 0.3, 10.0),
                Vec3::new(-10.0, 0.4, 11.0),
                Vec3::new(0.0, 1.2, 10.0),
                Vec3::new(8.0, 1.6, 6.0),
                Vec3::new(16.0, 1.0, 1.0),
                Vec3::new(24.0, 0.5, -4.0),
                Vec3::new(30.0, 0.4, -12.0),
                Vec3::new(24.0, 0.6, -19.0),
                Vec3::new(12.0, 0.6, -21.0),
                Vec3::new(0.0, 0.5, -20.0),
                Vec3::new(-12.0, 0.5, -18.0),
                Vec3::new(-22.0, 0.4, -13.0),
                Vec3::new(-28.0, 0.3, -3.0),
            ],
            TrackPreset::VortexLeap => {
                let mut pts = vec![
                    Vec3::new(-26.0, 0.4, 14.0),
                    Vec3::new(-16.0, 0.4, 17.0),
                    Vec3::new(-8.0, 0.4, 17.0),
                    Vec3::new(-4.4, 0.4, 17.0),
                ];
                append_vertical_loop(&mut pts, Vec3::new(-2.0, 0.4, 17.0), 7.6, 20);
                pts.push(Vec3::new(-2.0, 0.42, 17.0));
                pts.push(Vec3::new(2.0, 0.4, 17.0));
                pts.push(Vec3::new(12.0, 0.4, 17.0));
                // The leap: a rise, a crest with no track under it, then a landing.
                pts.extend_from_slice(&[
                    Vec3::new(18.0, 1.5, 16.0),
                    Vec3::new(22.5, 2.7, 15.0),
                    Vec3::new(25.5, 1.0, 12.5),
                    Vec3::new(27.0, 0.5, 7.0),
                    Vec3::new(28.0, 0.7, 0.0),
                    Vec3::new(24.0, 1.0, -8.0),
                    Vec3::new(16.0, 0.9, -14.0),
                    Vec3::new(6.0, 1.2, -18.0),
                    Vec3::new(-4.0, 0.9, -19.0),
                    Vec3::new(-14.0, 1.0, -18.0),
                    Vec3::new(-22.0, 0.7, -13.0),
                    Vec3::new(-26.0, 0.5, -3.0),
                ]);
                pts
            }
            TrackPreset::SkylineGauntlet => {
                let mut pts = vec![
                    Vec3::new(-28.0, 0.4, 6.0),
                    Vec3::new(-20.0, 0.4, 12.0),
                    Vec3::new(-12.0, 0.4, 14.0),
                    Vec3::new(-6.0, 0.4, 14.0),
                ];
                // Jump first, out of the fast left-hand sweep.
                pts.extend_from_slice(&[
                    Vec3::new(-1.0, 1.6, 13.0),
                    Vec3::new(3.5, 2.8, 12.0),
                    Vec3::new(7.0, 1.1, 10.0),
                    Vec3::new(10.0, 0.4, 8.0),
                ]);
                // Straight before the loop: the loop wants a square, fast entry, not
                // the end of the jump's arc.
                pts.extend_from_slice(&[
                    Vec3::new(13.0, 0.4, 8.0),
                    Vec3::new(16.0, 0.4, 8.0),
                    Vec3::new(19.0, 0.4, 8.0),
                ]);
                append_vertical_loop(&mut pts, Vec3::new(22.0, 0.4, 8.0), 7.2, 20);
                pts.push(Vec3::new(22.0, 0.42, 8.0));
                pts.extend_from_slice(&[
                    Vec3::new(27.0, 0.5, 8.0),
                    Vec3::new(33.0, 0.8, 2.0),
                    Vec3::new(34.0, 1.1, -8.0),
                    Vec3::new(27.0, 1.0, -15.0),
                    Vec3::new(16.0, 0.8, -18.0),
                    Vec3::new(4.0, 1.1, -19.0),
                    Vec3::new(-9.0, 0.9, -16.0),
                    Vec3::new(-18.0, 0.7, -10.0),
                    Vec3::new(-23.0, 0.5, -2.0),
                ]);
                pts
            }
            // A long coastal lap: a big ring with two bays and a gentle climb, about
            // twice the length of the ovals so an endurance race has room.
            TrackPreset::CoastlineMarathon => vec![
                Vec3::new(-62.0, 0.4, 0.0),
                Vec3::new(-58.0, 0.5, 22.0),
                Vec3::new(-44.0, 0.7, 38.0),
                Vec3::new(-24.0, 0.9, 46.0),
                Vec3::new(-6.0, 1.1, 42.0),
                Vec3::new(4.0, 1.2, 30.0),
                Vec3::new(8.0, 1.3, 16.0),
                Vec3::new(20.0, 1.5, 8.0),
                Vec3::new(38.0, 1.8, 10.0),
                Vec3::new(52.0, 2.0, 22.0),
                Vec3::new(60.0, 1.8, 38.0),
                Vec3::new(58.0, 1.4, 52.0),
                Vec3::new(44.0, 1.0, 60.0),
                Vec3::new(24.0, 3.2, 58.0),
                Vec3::new(10.0, 3.3, 46.0),
                Vec3::new(0.0, 2.8, 30.0),
                Vec3::new(-12.0, 1.0, 20.0),
                Vec3::new(-30.0, 0.4, 18.0),
                Vec3::new(-50.0, 0.4, 10.0),
            ],
            // A wide autodrome: two long straights joined by fast sweepers.
            TrackPreset::NeonAutodrome => vec![
                Vec3::new(-78.0, 0.4, 0.0),
                Vec3::new(-70.0, 0.5, 16.0),
                Vec3::new(-52.0, 0.6, 26.0),
                Vec3::new(-30.0, 0.6, 28.0),
                Vec3::new(-10.0, 0.6, 24.0),
                Vec3::new(6.0, 0.7, 30.0),
                Vec3::new(24.0, 0.7, 28.0),
                Vec3::new(46.0, 0.6, 24.0),
                Vec3::new(66.0, 0.5, 14.0),
                Vec3::new(76.0, 0.4, 0.0),
                Vec3::new(70.0, 0.4, -16.0),
                Vec3::new(52.0, 0.5, -26.0),
                Vec3::new(30.0, 0.6, -28.0),
                Vec3::new(10.0, 0.6, -24.0),
                Vec3::new(-8.0, 0.7, -30.0),
                Vec3::new(-28.0, 0.7, -28.0),
                Vec3::new(-50.0, 0.6, -22.0),
                Vec3::new(-68.0, 0.5, -12.0),
            ],
            // Long, fast and unfriendly: a vertical loop after the first sweeper and a
            // ramp crest on the back straight.
            TrackPreset::HyperloopMile => {
                let mut pts = vec![
                    Vec3::new(-70.0, 0.4, 0.0),
                    Vec3::new(-64.0, 0.5, 18.0),
                    Vec3::new(-48.0, 0.6, 28.0),
                    Vec3::new(-26.0, 0.6, 30.0),
                    Vec3::new(-10.0, 0.5, 26.0),
                    Vec3::new(-4.0, 0.4, 20.0),
                ];
                append_vertical_loop(&mut pts, Vec3::new(4.0, 0.4, 20.0), 7.5, 20);
                pts.extend_from_slice(&[
                    Vec3::new(14.0, 0.5, 22.0),
                    Vec3::new(34.0, 0.9, 26.0),
                    Vec3::new(54.0, 1.6, 24.0),
                    Vec3::new(66.0, 2.0, 12.0),
                    Vec3::new(70.0, 1.8, -4.0),
                    Vec3::new(62.0, 1.2, -20.0),
                    Vec3::new(44.0, 0.9, -30.0),
                    Vec3::new(22.0, 0.7, -32.0),
                    Vec3::new(0.0, 0.6, -28.0),
                    Vec3::new(-20.0, 0.5, -30.0),
                    Vec3::new(-42.0, 0.5, -28.0),
                    Vec3::new(-60.0, 0.4, -18.0),
                ]);
                pts
            }
            TrackPreset::SunsetOval => vec![
                Vec3::new(-30.0, 0.4, 0.0),
                Vec3::new(-26.0, 0.5, 8.0),
                Vec3::new(-17.0, 0.6, 12.0),
                Vec3::new(-6.0, 0.6, 12.0),
                Vec3::new(5.0, 0.6, 11.0),
                Vec3::new(16.0, 0.6, 9.0),
                Vec3::new(25.0, 0.5, 3.0),
                Vec3::new(27.0, 0.4, -4.0),
                Vec3::new(23.0, 0.4, -11.0),
                Vec3::new(13.0, 0.5, -14.0),
                Vec3::new(2.0, 0.6, -15.0),
                Vec3::new(-9.0, 0.6, -14.0),
                Vec3::new(-19.0, 0.5, -10.0),
                Vec3::new(-27.0, 0.4, -5.0),
            ],
            TrackPreset::NeonSpiral => {
                let mut pts = vec![
                    Vec3::new(-26.0, 0.4, 12.0),
                    Vec3::new(-18.0, 0.5, 15.0),
                    Vec3::new(-10.0, 0.5, 15.0),
                    Vec3::new(-4.4, 0.4, 15.0),
                ];
                append_vertical_loop(&mut pts, Vec3::new(-2.0, 0.4, 15.0), 7.0, 20);
                pts.push(Vec3::new(-2.0, 0.42, 15.0));
                pts.extend_from_slice(&[
                    Vec3::new(3.0, 0.8, 14.0),
                    Vec3::new(10.0, 2.2, 12.0),
                    Vec3::new(15.0, 3.0, 7.0),
                    Vec3::new(17.0, 2.4, 0.0),
                    Vec3::new(14.0, 1.2, -7.0),
                    Vec3::new(7.0, 0.8, -11.0),
                    Vec3::new(-1.0, 1.6, -12.0),
                    Vec3::new(-9.0, 2.0, -16.0),
                    Vec3::new(-18.0, 1.0, -14.0),
                    Vec3::new(-24.0, 0.6, -5.0),
                    Vec3::new(-27.0, 0.4, 4.0),
                ]);
                pts
            }
            TrackPreset::MidnightMile => vec![
                Vec3::new(-28.0, 0.4, 0.0),
                Vec3::new(-22.0, 0.6, 8.0),
                Vec3::new(-14.0, 0.8, 12.0),
                Vec3::new(-6.0, 0.7, 9.0),
                Vec3::new(0.0, 0.6, 2.0),
                Vec3::new(6.0, 0.7, -4.0),
                Vec3::new(14.0, 0.9, -8.0),
                Vec3::new(22.0, 1.1, -5.0),
                Vec3::new(28.0, 0.9, 3.0),
                Vec3::new(26.0, 0.7, 12.0),
                Vec3::new(18.0, 0.6, 17.0),
                Vec3::new(8.0, 0.5, 18.0),
                Vec3::new(-2.0, 0.6, 16.0),
                Vec3::new(-12.0, 0.7, 17.0),
                Vec3::new(-21.0, 0.6, 13.0),
                Vec3::new(-26.0, 0.5, 7.0),
            ],
            TrackPreset::HarborSprint | TrackPreset::DuneRidge | TrackPreset::NeonArena => {
                super::track_curves_extra::control_points(self)
            }
            TrackPreset::CoastlineUltra | TrackPreset::GrandTour => {
                super::track_curves_long::control_points(self)
            }
            TrackPreset::SerpentineRun | TrackPreset::NeonSerpentine => {
                super::track_curves_serpentine::control_points(self)
            }
            TrackPreset::GravelRush
            | TrackPreset::WetHarbor
            | TrackPreset::AlpineClimb
            | TrackPreset::GlacierSprint => super::track_curves_ground::control_points(self),
            TrackPreset::Velodrome | TrackPreset::Parabolica => {
                super::track_curves_banked::control_points(self)
            }
        }
    }
}
