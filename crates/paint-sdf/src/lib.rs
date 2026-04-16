//! paint-sdf — SDF ツリーの評価と Marching Cubes メッシュ化。
//!
//! 現段階ではインターフェースとプリミティブの CPU 評価のみ。
//! 将来的に wgpu コンピュートシェーダーで GPU 評価に置き換え可能な設計にしておく。

pub mod evaluate;
pub mod marching_cubes;
pub mod mesh;

pub use evaluate::{evaluate, SdfEvaluator};
pub use mesh::{Mesh, Vertex};
