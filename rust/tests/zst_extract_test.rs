// 3.7.1: game zips packed with zstd (src/bin/pack_zst.rs) unpack like the deflate ones, with
// a made-up 3 MB file.
// Run: cargo test --release --test zst_extract_test
#[path = "../src/core.rs"]
#[allow(dead_code)]
mod core;
use core::*;
use std::fs;

#[test]
fn zstd_zip_unpacks() {
    let tmp = std::env::temp_dir().join(format!("fl_zst_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    // a file with some repetition (compressible) and some noise
    let mut data = Vec::new();
    let mut x: u32 = 12345;
    for i in 0..3_000_000u32 {
        x = x.wrapping_mul(1103515245).wrapping_add(12345);
        data.push(if i % 3 == 0 { (x >> 16) as u8 } else { (i % 251) as u8 });
    }
    let src = tmp.join("Game.x86_64");
    fs::write(&src, &data).unwrap();
    let zp = tmp.join("g.zip");
    let st = std::process::Command::new(env!("CARGO_BIN_EXE_pack_zst")).arg(&zp).arg(&src).status().unwrap();
    assert!(st.success());
    // it really is zstd (method 93)
    let mut z = zip::ZipArchive::new(fs::File::open(&zp).unwrap()).unwrap();
    assert_eq!(z.by_index(0).unwrap().compression(), zip::CompressionMethod::Zstd);
    drop(z);
    let out = tmp.join("out");
    extract(&zp, &out).unwrap();
    let back = fs::read(out.join("Game.x86_64")).unwrap();
    assert_eq!(back, data);
    let _ = fs::remove_dir_all(&tmp);
}
