//! paint-core — ドキュメントモデル、コマンド、履歴。
//!
//! このクレートは UI や GPU に依存しない純粋なロジック層。
//! 三面図スケッチ、SDF ベースのボリューム定義、テクスチャレイヤーを保持する。

pub mod document;
pub mod sketch;
pub mod volume;
pub mod texture;
pub mod command;
pub mod history;
pub mod id;

pub use document::Document;
pub use id::{LayerId, StrokeId, NodeId};
