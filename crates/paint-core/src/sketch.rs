use glam::Vec2;

use crate::id::StrokeId;

/// 三面図のどのビューかを識別する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewAxis {
    /// XY 平面 (Z の正方向から見た図)
    Front,
    /// ZY 平面 (X の正方向から見た図)
    Side,
    /// XZ 平面 (Y の正方向から見た図)
    Top,
}

/// 三面図スケッチ全体。各ビューに独立してストローク / シェイプを持つ。
#[derive(Default)]
pub struct SketchModel {
    pub front: SketchView,
    pub side: SketchView,
    pub top: SketchView,
}

impl SketchModel {
    pub fn view(&self, axis: ViewAxis) -> &SketchView {
        match axis {
            ViewAxis::Front => &self.front,
            ViewAxis::Side => &self.side,
            ViewAxis::Top => &self.top,
        }
    }

    pub fn view_mut(&mut self, axis: ViewAxis) -> &mut SketchView {
        match axis {
            ViewAxis::Front => &mut self.front,
            ViewAxis::Side => &mut self.side,
            ViewAxis::Top => &mut self.top,
        }
    }
}

#[derive(Default)]
pub struct SketchView {
    pub strokes: Vec<SketchStroke>,
    pub shapes: Vec<ShapePrimitive2D>,
}

/// 三面図上のストローク。形状生成 (SDF) の入力になる。
pub struct SketchStroke {
    pub id: StrokeId,
    pub points: Vec<StrokePoint>,
    pub role: StrokeRole,
    pub thickness: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrokeRole {
    /// 肉付け (SDF union)
    Additive,
    /// 削る (SDF subtract)
    Subtractive,
    /// 補助線 — 形状には影響しない
    Guide,
}

/// サンプリングされた 1 点。タブレット入力を想定。
#[derive(Debug, Clone, Copy)]
pub struct StrokePoint {
    pub pos: Vec2,
    pub pressure: f32,
    pub tilt: Vec2,
    pub timestamp_us: u64,
}

/// 三面図上に配置される 2D プリミティブシェイプ。
pub enum ShapePrimitive2D {
    Circle { center: Vec2, radius: f32 },
    Rect { min: Vec2, max: Vec2 },
}
