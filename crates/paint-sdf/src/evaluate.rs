use glam::Vec3;
use paint_core::volume::SdfNode;

/// SDF の CPU 評価。GPU 実装に差し替え可能なインターフェース。
pub trait SdfEvaluator {
    /// 点 `p` における SDF 値を返す。負なら内部、正なら外部。
    fn distance(&self, p: Vec3) -> f32;
}

impl SdfEvaluator for SdfNode {
    fn distance(&self, p: Vec3) -> f32 {
        evaluate(self, p)
    }
}

/// SDF ノードを点 `p` で評価する。
pub fn evaluate(node: &SdfNode, p: Vec3) -> f32 {
    match node {
        SdfNode::Empty => f32::INFINITY,

        SdfNode::Sphere { center, radius, .. } => (p - *center).length() - radius,

        SdfNode::Box {
            center,
            half_extents,
            ..
        } => {
            let q = (p - *center).abs() - *half_extents;
            q.max(Vec3::ZERO).length() + q.x.max(q.y.max(q.z)).min(0.0)
        }

        SdfNode::Cone { .. } => {
            // TODO: 正確な円錐 SDF を実装。現状はスタブ。
            f32::INFINITY
        }

        SdfNode::Cylinder {
            center,
            axis,
            radius,
            height,
            ..
        } => {
            let axis = axis.normalize_or_zero();
            let rel = p - *center;
            let along = rel.dot(axis);
            let radial = (rel - axis * along).length();
            let d_radial = radial - radius;
            let d_height = along.abs() - height * 0.5;
            d_radial.max(d_height)
        }

        SdfNode::ExtrudedStroke { .. } => {
            // TODO: ストロークのルックアップと押し出し距離の計算。
            f32::INFINITY
        }

        SdfNode::Union {
            children, smooth, ..
        } => children
            .iter()
            .map(|c| evaluate(c, p))
            .fold(f32::INFINITY, |a, b| smooth_min(a, b, *smooth)),

        SdfNode::Subtract { a, b, smooth, .. } => {
            let da = evaluate(a, p);
            let db = evaluate(b, p);
            smooth_max(da, -db, *smooth)
        }

        SdfNode::Intersect { a, b, .. } => evaluate(a, p).max(evaluate(b, p)),

        SdfNode::Transform { child, matrix, .. } => {
            let inv = matrix.inverse();
            let local = inv.transform_point3(p);
            evaluate(child, local)
        }
    }
}

/// 指数関数ベースのスムーズ最小値 (k=0 で通常 min)。
fn smooth_min(a: f32, b: f32, k: f32) -> f32 {
    if k <= 0.0 {
        return a.min(b);
    }
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    (b * (1.0 - h) + a * h) - k * h * (1.0 - h)
}

fn smooth_max(a: f32, b: f32, k: f32) -> f32 {
    -smooth_min(-a, -b, k)
}
