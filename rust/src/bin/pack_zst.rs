//! 3.7.1: packs game builds as zip with zstd (level 19) for the launcher's "zst" downloads (~19 % smaller than deflate,
//! unpacked about as fast). Python's zipfile can't write zstd, so the release scripts call this.
//!   pack_zst <out.zip> <file> [<file>...]   (each file at the zip's root; run flags kept for Linux)
use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::CompressionMethod;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 {
        eprintln!("usage: pack_zst <out.zip> <file> [<file>...]");
        std::process::exit(2);
    }
    let out = fs::File::create(&args[0]).expect("can't write the zip");
    let mut z = zip::ZipWriter::new(out);
    for f in &args[1..] {
        let p = Path::new(f);
        let name = p.file_name().expect("no file name").to_string_lossy().to_string();
        #[cfg(unix)]
        let mode = {
            use std::os::unix::fs::PermissionsExt;
            fs::metadata(p).expect("missing file").permissions().mode() & 0o777
        };
        #[cfg(not(unix))]
        let mode = 0o644;
        let size = fs::metadata(p).expect("missing file").len();
        let opts = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Zstd)
            .compression_level(Some(19))
            .unix_permissions(mode)
            .large_file(size >= 0xFFFF_FFFF);
        z.start_file(name, opts).expect("zip entry");
        let mut buf = Vec::with_capacity(size as usize);
        fs::File::open(p).expect("can't read").read_to_end(&mut buf).expect("can't read");
        z.write_all(&buf).expect("zip write");
    }
    z.finish().expect("zip finish");
}
