//! 3.7.1: packs game builds as zip with zstd (level 19) for the launcher's "zst" downloads (~19 % smaller than deflate,
//! unpacked about as fast). Python's zipfile can't write zstd, so the release scripts call this.
//!   pack_zst <out.zip> <file> [<file>...]              each file at the zip's root (run flags kept for Linux)
//!   pack_zst --base <dir> <out.zip> <file> [<file>...]  3.9.0: names relative to <dir> (music/daybreak.ogg)
//!   pack_zst --blob <in> <out.zst>                      3.9.0: one file as a zstd blob (updates by file)
use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::CompressionMethod;

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(|a| a.as_str()) == Some("--blob") {
        if args.len() != 3 {
            eprintln!("usage: pack_zst --blob <in> <out.zst>");
            std::process::exit(2);
        }
        let data = fs::read(&args[1]).expect("can't read");
        let tmp = format!("{}.part", args[2]);
        let mut enc = zstd::stream::write::Encoder::new(fs::File::create(&tmp).expect("can't write the blob"), 19).expect("zstd");
        enc.include_checksum(true).expect("zstd");
        enc.write_all(&data).expect("zstd write");
        enc.finish().expect("zstd finish").sync_all().expect("sync");
        // check it before it gets its real name: unpacks to the very same bytes
        let back = zstd::stream::decode_all(fs::File::open(&tmp).expect("can't read the blob")).expect("the blob doesn't unpack");
        assert!(back == data, "the blob doesn't unpack to the same bytes");
        fs::rename(&tmp, &args[2]).expect("can't name the blob");
        return;
    }
    let mut base: Option<String> = None;
    if args.first().map(|a| a.as_str()) == Some("--base") && args.len() > 1 {
        base = Some(args[1].clone());
        args.drain(0..2);
    }
    if args.len() < 2 {
        eprintln!("usage: pack_zst [--base <dir>] <out.zip> <file> [<file>...]  |  pack_zst --blob <in> <out.zst>");
        std::process::exit(2);
    }
    let out = fs::File::create(&args[0]).expect("can't write the zip");
    let mut z = zip::ZipWriter::new(out);
    for f in &args[1..] {
        let p = Path::new(f);
        let name = match &base {
            Some(b) => p.strip_prefix(b).expect("file outside --base").components()
                .map(|c| c.as_os_str().to_string_lossy().to_string()).collect::<Vec<_>>().join("/"),
            None => p.file_name().expect("no file name").to_string_lossy().to_string(),
        };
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
