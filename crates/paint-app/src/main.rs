//! paint-app — エントリポイント。
//!
//! Phase 1 (骨格): 各クレートを繋いでドキュメントを生成できることを確認する。
//! Phase 2 以降で winit + wgpu + egui を統合して実際のウィンドウを立ち上げる。

use paint_core::Document;

fn main() {
    env_logger::init();

    let doc = Document::default();
    log::info!(
        "paint-app started: sketch views=3, sdf_root=empty, volume_res={:?}",
        doc.volume.resolution
    );

    println!("RustGUI skeleton — Phase 1");
    println!("  sketch model: front/side/top views initialized");
    println!("  volume model: resolution {:?}", doc.volume.resolution);
    println!("  history: can_undo={} can_redo={}", doc.history.can_undo(), doc.history.can_redo());
}
