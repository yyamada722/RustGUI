use paint_sdf::Mesh;

use crate::context::RenderContext;

/// 生成された 3D メッシュをボリュームテクスチャとともにプレビュー描画する。
pub struct PreviewRenderer {
    ctx: RenderContext,
}

impl PreviewRenderer {
    pub fn new(ctx: RenderContext) -> Self {
        Self { ctx }
    }

    pub fn render(&mut self, _mesh: &Mesh, _target: &wgpu::TextureView) {
        // TODO: 軌道カメラ、ライティング、ボリュームテクスチャの 3D サンプリング。
    }

    pub fn context(&self) -> &RenderContext {
        &self.ctx
    }
}
