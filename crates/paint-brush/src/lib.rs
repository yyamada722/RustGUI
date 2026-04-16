//! paint-brush — ブラシ定義。
//!
//! 2 系統のブラシを扱う:
//! - `ShapeBrush`: 形状 (Step 1/2) を作るためのブラシ
//! - `DrawingBrush`: テクスチャペイント (Step 3) 用の Photoshop 風ブラシ

pub mod drawing;
pub mod shape;

pub use drawing::{BrushDynamics, BrushShape, BrushTexture, BrushTip, ColorJitter, DrawingBrush};
pub use shape::ShapeBrush;
