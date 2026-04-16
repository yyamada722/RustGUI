use glam::{UVec3, Vec3};
use paint_core::volume::{Bounds, SdfNode};

use crate::evaluate;
use crate::mesh::Mesh;

/// Marching Cubes でメッシュを生成する。
///
/// 現段階はスタブ。実装時は標準的な Paul Bourke テーブルを用いる。
pub fn extract_mesh(_node: &SdfNode, _bounds: Bounds, _resolution: UVec3) -> Mesh {
    // TODO: Marching Cubes を実装する。
    // 1. 格子点で SDF を評価
    // 2. 各セルの 8 頂点符号パターンから三角形を出力
    // 3. 法線は SDF の勾配から計算
    Mesh::default()
}

/// SDF の勾配 (数値微分) から法線を計算する。
pub fn gradient(node: &SdfNode, p: Vec3, eps: f32) -> Vec3 {
    let dx = evaluate(node, p + Vec3::X * eps) - evaluate(node, p - Vec3::X * eps);
    let dy = evaluate(node, p + Vec3::Y * eps) - evaluate(node, p - Vec3::Y * eps);
    let dz = evaluate(node, p + Vec3::Z * eps) - evaluate(node, p - Vec3::Z * eps);
    Vec3::new(dx, dy, dz).normalize_or_zero()
}
