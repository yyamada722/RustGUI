use glam::UVec3;

/// 3D ボリューム上のテクスチャモデル。
///
/// 初期段階ではボリュームテクスチャ方式 (3D テクスチャに直接描画) を採用する。
/// SDF と相性がよく、UV アンラップ不要で実装が素直。
#[derive(Default)]
pub struct TextureModel {
    pub layers: Vec<TextureLayer>,
    pub mode: PaintMode,
}

#[derive(Debug, Clone, Copy, Default)]
pub enum PaintMode {
    /// 3D ボリュームテクスチャに直接描く。初期実装の推奨モード。
    #[default]
    Volumetric,
    /// UV マップへ投影して描く (将来実装)。
    UvProjection,
    /// 3D ビューから投影して描く (将来実装)。
    ScreenProjection,
}

pub struct TextureLayer {
    pub name: String,
    pub visible: bool,
    pub opacity: f32,
    pub blend_mode: BlendMode,
    pub channels: MaterialChannels,
}

#[derive(Debug, Clone, Copy, Default)]
pub enum BlendMode {
    #[default]
    Normal,
    Multiply,
    Screen,
    Overlay,
    Add,
}

/// PBR マテリアルチャンネル。各チャンネルは独立したテクスチャを持てる。
#[derive(Default)]
pub struct MaterialChannels {
    pub albedo: Option<TextureHandle>,
    pub roughness: Option<TextureHandle>,
    pub metallic: Option<TextureHandle>,
    pub normal: Option<TextureHandle>,
    pub height: Option<TextureHandle>,
}

/// GPU リソースへのハンドル。実体は paint-render 側で管理する。
#[derive(Debug, Clone, Copy)]
pub struct TextureHandle {
    pub id: u64,
    pub resolution: UVec3,
}
