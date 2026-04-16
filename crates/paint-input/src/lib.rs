//! paint-input — ペン入力と手ぶれ補正。
//!
//! winit / プラットフォーム固有の筆圧 API から受け取ったイベントを
//! 正規化された `PenEvent` に変換する層。初期段階ではマウス入力のみ対応。

pub mod pen_event;
pub mod stabilizer;

pub use pen_event::{PenButton, PenEvent, PenPhase};
pub use stabilizer::{Stabilizer, StabilizerConfig};
