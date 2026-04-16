use paint_core::volume::VolumeModel;
use paint_sdf::Mesh;

use crate::context::RenderContext;

/// SDF ツリーを評価してボリュームテクスチャとメッシュを生成する。
pub struct VolumeRenderer {
    ctx: RenderContext,
    cached_mesh: Mesh,
}

impl VolumeRenderer {
    pub fn new(ctx: RenderContext) -> Self {
        Self {
            ctx,
            cached_mesh: Mesh::default(),
        }
    }

    /// 変更があった場合に限り SDF を再評価してメッシュ化する。スタブ。
    pub fn update(&mut self, volume: &VolumeModel) {
        if !volume.cache.dirty {
            return;
        }
        // TODO: paint-sdf の marching_cubes::extract_mesh を呼び出し、
        //       生成メッシュを GPU バッファにアップロードする。
        //       将来的にはコンピュートシェーダーで GPU 上で直接メッシュ化する。
    }

    pub fn mesh(&self) -> &Mesh {
        &self.cached_mesh
    }

    pub fn context(&self) -> &RenderContext {
        &self.ctx
    }
}
