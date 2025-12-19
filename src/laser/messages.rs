use bevy::prelude::*;

#[derive(Message)]
pub struct SpawnLaser {
    pub x: f32,
    pub y: f32,
    pub direction: Vec2,
}
