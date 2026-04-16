use crate::id::{LayerId, StrokeId};
use crate::sketch::{SketchStroke, ViewAxis};
use crate::volume::SdfNode;

/// ドキュメントへの変更を表現するコマンド。
/// 各コマンドは apply / revert できるように設計される (History で使用)。
pub enum Command {
    AddSketchStroke {
        view: ViewAxis,
        stroke: SketchStroke,
    },
    RemoveSketchStroke {
        view: ViewAxis,
        stroke_id: StrokeId,
    },
    AddSdfNode {
        parent: Option<StrokeId>,
        node: SdfNode,
    },
    PaintVolume {
        layer: LayerId,
        // 実装時: ダーティな 3D タイルリスト、差分バッファ
    },
}
