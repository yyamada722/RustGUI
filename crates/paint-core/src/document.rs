use glam::UVec3;

use crate::history::History;
use crate::sketch::SketchModel;
use crate::texture::TextureModel;
use crate::volume::VolumeModel;

/// アプリケーションが扱う単一のドキュメント。
///
/// 3 つのモデルを束ねる:
/// - `sketch`: Step 1 — 三面図の 2D ストローク
/// - `volume`: Step 2 — SDF ツリーと評価結果
/// - `texture`: Step 3 — 生成されたボリューム上のテクスチャレイヤー
pub struct Document {
    pub sketch: SketchModel,
    pub volume: VolumeModel,
    pub texture: TextureModel,
    pub history: History,
}

impl Document {
    pub fn new(volume_resolution: UVec3) -> Self {
        Self {
            sketch: SketchModel::default(),
            volume: VolumeModel::new(volume_resolution),
            texture: TextureModel::default(),
            history: History::default(),
        }
    }
}

impl Default for Document {
    fn default() -> Self {
        Self::new(UVec3::splat(128))
    }
}
