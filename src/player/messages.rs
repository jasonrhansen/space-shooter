use bevy::prelude::*;

#[derive(Message, Eq, PartialEq, Clone, Copy, Debug)]
pub enum PlayerThrusterChanged {
    Forward,
    Backward,
    None,
}
