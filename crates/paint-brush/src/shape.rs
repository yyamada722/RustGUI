use glam::Vec3;

/// 形状を作るためのブラシ。三面図 (2D) と 3D 空間の両方に対応。
pub enum ShapeBrush {
    // ── 2D シェイプ (三面図上で使用) ──
    Circle2D { radius_by_pressure: bool },
    Rectangle2D,
    Freehand2D { smoothing: f32 },

    // ── 3D プリミティブ (直接 3D 空間に配置) ──
    Sphere3D { radius: f32 },
    Box3D { size: Vec3 },
    Cone3D { angle_rad: f32, height: f32 },
    Cylinder3D { radius: f32, height: f32 },
}
