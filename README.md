# RustGUI — Sketch-Based 3D Paint

実験的な 2D ペイント + スケッチベース 3D モデリング + 3D テクスチャペイントアプリケーション。

## コンセプト

```
[三面図ストローク] → [SDF による 3D 形状生成] → [3D モデルへのテクスチャペイント]
 (正面 / 側面 / 上面)   (Marching Cubes でメッシュ化)   (ボリュームテクスチャ)
```

ユーザーは正面・側面・上面の 3 ビューに 2D ストロークで輪郭を描き、システムが SDF (符号付き距離場) ツリーとして 3D 形状を合成する。生成されたメッシュに対して Photoshop 風のブラシでテクスチャを描き込める。

## ワークスペース構成

| クレート | 役割 |
|---|---|
| `paint-core` | ドキュメント・スケッチ・ボリューム・テクスチャのデータモデル、Undo/Redo |
| `paint-sdf` | SDF ノードツリーの評価、Marching Cubes によるメッシュ化 |
| `paint-brush` | ShapeBrush (形状用) と DrawingBrush (描画用) の定義 |
| `paint-input` | 筆圧・傾きなどのペン入力、手ぶれ補正 |
| `paint-render` | wgpu ベースの 2D スケッチ描画 + 3D プレビューレンダラ |
| `paint-app` | egui + winit による UI 統合、エントリポイント |

## ビルド

```bash
cargo check
cargo run -p paint-app
```

## ステータス

Phase 1: ワークスペース骨格構築中。各クレートはスタブ実装で型定義のみ整備。
