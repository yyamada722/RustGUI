use glam::Vec2;

use crate::pen_event::PenEvent;

/// 手ぶれ補正 (指数移動平均ベース)。実際の描画に使う前の前段フィルタ。
pub struct Stabilizer {
    config: StabilizerConfig,
    smoothed_pos: Option<Vec2>,
}

#[derive(Debug, Clone, Copy)]
pub struct StabilizerConfig {
    /// 0.0 (無補正) 〜 1.0 (強い遅延) の平滑化係数。
    pub smoothing: f32,
}

impl Default for StabilizerConfig {
    fn default() -> Self {
        Self { smoothing: 0.3 }
    }
}

impl Stabilizer {
    pub fn new(config: StabilizerConfig) -> Self {
        Self {
            config,
            smoothed_pos: None,
        }
    }

    pub fn reset(&mut self) {
        self.smoothed_pos = None;
    }

    pub fn process(&mut self, mut event: PenEvent) -> PenEvent {
        let alpha = 1.0 - self.config.smoothing.clamp(0.0, 0.99);
        let smoothed = match self.smoothed_pos {
            Some(prev) => prev.lerp(event.pos, alpha),
            None => event.pos,
        };
        self.smoothed_pos = Some(smoothed);
        event.pos = smoothed;
        event
    }
}
