//! paint-render — wgpu ベースのレンダラ群。
//!
//! レンダリングパスは大きく 3 つ:
//! 1. Sketch Raster: 三面図の 2D ストロークをラスタ化
//! 2. SDF Evaluation + Meshing: SDF ツリーをボリューム化してメッシュ抽出
//! 3. 3D Preview: 生成メッシュ + ボリュームテクスチャをプレビュー

pub mod context;
pub mod sketch_renderer;
pub mod volume_renderer;
pub mod preview_renderer;

pub use context::RenderContext;
pub use preview_renderer::PreviewRenderer;
pub use sketch_renderer::SketchRenderer;
pub use volume_renderer::VolumeRenderer;
