/// Photoshop 風の描画用ブラシ。テクスチャペイント段階で使用。
pub struct DrawingBrush {
    pub shape: BrushShape,
    pub tip: BrushTip,
    pub dynamics: BrushDynamics,
    pub spacing: f32,
    pub scatter: f32,
    pub color_jitter: ColorJitter,
    pub texture: Option<BrushTexture>,
    pub dual_brush: Option<Box<DrawingBrush>>,
}

#[derive(Debug, Clone, Copy)]
pub enum BrushShape {
    Circle,
    Custom { tip_id: u64 },
}

/// ブラシ先端形状。硬さとサイズを持つ。
#[derive(Debug, Clone, Copy)]
pub struct BrushTip {
    pub size: f32,
    pub hardness: f32,
    pub angle: f32,
    pub roundness: f32,
}

/// 筆圧 / 傾きに対する応答設定。
#[derive(Debug, Clone, Copy, Default)]
pub struct BrushDynamics {
    pub size_pressure: f32,
    pub size_tilt: f32,
    pub opacity_pressure: f32,
    pub flow_pressure: f32,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ColorJitter {
    pub hue: f32,
    pub saturation: f32,
    pub brightness: f32,
}

/// スタンプに使うテクスチャ。Photoshop のテクスチャブラシ相当。
pub struct BrushTexture {
    pub texture_id: u64,
    pub scale: f32,
    pub contrast: f32,
    pub depth: f32,
}
