use glam::{Mat4, UVec3, Vec3};

use crate::id::{NodeId, StrokeId};
use crate::sketch::ViewAxis;

/// SDF ベースの 3D ボリューム定義。
///
/// `root` はプロシージャル定義で、編集に応じて SDF フィールドを再評価し、
/// Marching Cubes によってメッシュ化される。
pub struct VolumeModel {
    pub root: SdfNode,
    pub resolution: UVec3,
    /// ボリュームのワールド空間上のバウンディングボックス。
    pub bounds: Bounds,
    /// 評価結果のキャッシュ。paint-sdf が充填する。
    pub cache: VolumeCache,
}

impl VolumeModel {
    pub fn new(resolution: UVec3) -> Self {
        Self {
            root: SdfNode::Empty,
            resolution,
            bounds: Bounds {
                min: Vec3::splat(-1.0),
                max: Vec3::splat(1.0),
            },
            cache: VolumeCache::default(),
        }
    }

    /// SDF ツリーを変更した際にキャッシュを無効化する。
    pub fn mark_dirty(&mut self) {
        self.cache.dirty = true;
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Bounds {
    pub min: Vec3,
    pub max: Vec3,
}

/// 評価結果のキャッシュ。実際のテクスチャ / メッシュは paint-render が保持する。
#[derive(Default)]
pub struct VolumeCache {
    pub dirty: bool,
    pub mesh_version: u64,
}

/// SDF ノードツリー。プリミティブ、合成、変形を表現する。
pub enum SdfNode {
    Empty,

    Sphere {
        id: NodeId,
        center: Vec3,
        radius: f32,
    },
    Box {
        id: NodeId,
        center: Vec3,
        half_extents: Vec3,
    },
    Cone {
        id: NodeId,
        apex: Vec3,
        axis: Vec3,
        angle_rad: f32,
        height: f32,
    },
    Cylinder {
        id: NodeId,
        center: Vec3,
        axis: Vec3,
        radius: f32,
        height: f32,
    },

    /// 三面図のストロークを押し出して作られたノード。
    ExtrudedStroke {
        id: NodeId,
        view: ViewAxis,
        stroke: StrokeId,
        depth: f32,
    },

    Union {
        id: NodeId,
        children: Vec<SdfNode>,
        smooth: f32,
    },
    Subtract {
        id: NodeId,
        a: Box<SdfNode>,
        b: Box<SdfNode>,
        smooth: f32,
    },
    Intersect {
        id: NodeId,
        a: Box<SdfNode>,
        b: Box<SdfNode>,
    },

    Transform {
        id: NodeId,
        child: Box<SdfNode>,
        matrix: Mat4,
    },
}
