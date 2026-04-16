use glam::Vec2;

/// 正規化されたペン (またはマウス) 入力イベント。
#[derive(Debug, Clone, Copy)]
pub struct PenEvent {
    pub phase: PenPhase,
    pub pos: Vec2,
    pub pressure: f32,
    pub tilt: Vec2,
    pub button: PenButton,
    pub timestamp_us: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PenPhase {
    Begin,
    Move,
    End,
    Cancel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PenButton {
    None,
    Primary,
    Secondary,
    Eraser,
}
