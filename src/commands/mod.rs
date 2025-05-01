pub mod serde;

#[derive(Debug)]
pub enum Module {
    Actuator,
    Light,
    Drive,
}

#[derive(Debug, Copy, Clone)]
pub enum ActuatorCommand {
    Idle,
    Forward,
    Reverse,
}

#[derive(Copy, Clone, Debug)]
pub enum DriveCommand {
    SetVector(Vector2d),
}
#[derive(Copy, Clone, Debug)]
pub struct Vector2d {
    pub x: f32,
    pub y: f32,
}

#[derive(Copy, Clone, Debug)]
pub enum LightCommand {
    On,
    Off,
    Blink,
}
