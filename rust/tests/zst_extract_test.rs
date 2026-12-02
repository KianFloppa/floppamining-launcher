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

// The whole install path with a zstd zip: download (a one-shot local web server), sha256 check, unpack, version file.
#[test]
fn zstd_install() {
    use std::io::{Read, Write};
    let tmp = std::env::temp_dir().join(format!("fl_zsti_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let data: Vec<u8> = (0..2_000_000u32).map(|i| (i % 97) as u8 ^ (i >> 13) as u8).collect();
    let src = tmp.join("Game.x86_64");
    fs::write(&src, &data).unwrap();
    let zp = tmp.join("g.zip");
    assert!(std::process::Command::new(env!("CARGO_BIN_EXE_pack_zst")).arg(&zp).arg(&src).status().unwrap().success());
    let body = fs::read(&zp).unwrap();
    let sha = sha256_file(&zp);
    let srv = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = srv.local_addr().unwrap().port();
    let h = std::thread::spawn(move || {
        let (mut s, _) = srv.accept().unwrap();
        let mut buf = [0u8; 4096];
        let _ = s.read(&mut buf);
        let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nContent-Type: application/zip\r\nConnection: close\r\n\r\n", body.len());
        let _ = s.write_all(&body);
    });
    let dir = tmp.join("game");
    install_into(&dir, "zst_test_download.zip", &format!("http://127.0.0.1:{port}/g.zip"), &sha, "9.9.9", "Game.x86_64", &|_, _| {}).unwrap();
    h.join().unwrap();
    assert_eq!(fs::read(dir.join("Game.x86_64")).unwrap(), data);
    assert_eq!(fs::read_to_string(dir.join("version.txt")).unwrap(), "9.9.9");
    let _ = fs::remove_dir_all(&tmp);
}
