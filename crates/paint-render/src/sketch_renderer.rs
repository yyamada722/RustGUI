use paint_core::sketch::SketchView;

use crate::context::RenderContext;

/// 三面図の 2D ストロークをテクスチャへラスタ化する。
pub struct SketchRenderer {
    ctx: RenderContext,
}

impl SketchRenderer {
    pub fn new(ctx: RenderContext) -> Self {
        Self { ctx }
    }

    /// 指定ビューのストロークを描画先テクスチャへ焼き込む。スタブ。
    pub fn render(&mut self, _view: &SketchView, _target: &wgpu::TextureView) {
        // TODO: ストロークを線分 / クアッドストリップとして三角形に展開し、
        //       太さとアンチエイリアスをシェーダで計算して出力する。
    }

    pub fn context(&self) -> &RenderContext {
        &self.ctx
    }
}
