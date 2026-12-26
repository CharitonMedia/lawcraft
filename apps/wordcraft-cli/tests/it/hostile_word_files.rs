//! A Word file that is cut short, or that declares a part larger than the reader allows, fails
//! with an error and writes nothing.

use std::path::Path;
use std::process::{Command, Output};

fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_wordcraft-cli")).args(args).output().unwrap()
}

/// A Word file written by the CLI itself.
fn word_file(dir: &Path) -> Vec<u8> {
    let path = dir.join("good.docx");
    let path = path.to_str().unwrap();
    let made = cli(&["run", "--template", "blank", "--cmd", r#"text.insert={"text":"Hello"}"#, "--save", path]);
    assert!(made.status.success(), "stderr: {}", String::from_utf8_lossy(&made.stderr));
    std::fs::read(path).unwrap()
}

/// `convert` on `bytes` as a Word file: its result, and whether it wrote its output.
fn convert(dir: &Path, name: &str, bytes: &[u8]) -> (Output, bool) {
    let (src, out) = (dir.join(name), dir.join(format!("{name}.out.docx")));
    std::fs::write(&src, bytes).unwrap();
    let r = cli(&["convert", src.to_str().unwrap(), out.to_str().unwrap()]);
    (r, out.exists())
}

#[test]
fn malformed_and_oversized_word_files_fail_without_output() {
    let dir = std::env::temp_dir().join(format!("wordcraft-cli-hostile-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let good = word_file(&dir);

    let (whole, wrote_whole) = convert(&dir, "whole.docx", &good);
    let (cut, wrote_cut) = convert(&dir, "cut.docx", &good[..good.len() / 2]);
    // Every entry declares more than the reader inflates for one part.
    let mut big = good.clone();
    for (sig, at) in [([0x50u8, 0x4B, 0x03, 0x04], 22), ([0x50, 0x4B, 0x01, 0x02], 24)] {
        let found: Vec<usize> = big.windows(4).enumerate().filter(|(_, w)| *w == sig).map(|(i, _)| i).collect();
        for pos in found {
            big[pos + at..pos + at + 4].copy_from_slice(&0x7FFF_FFFFu32.to_le_bytes());
        }
    }
    let (oversized, wrote_oversized) = convert(&dir, "oversized.docx", &big);
    let _ = std::fs::remove_dir_all(&dir);

    assert!(whole.status.success() && wrote_whole, "stderr: {}", String::from_utf8_lossy(&whole.stderr));
    for (what, r, wrote) in [("cut short", cut, wrote_cut), ("oversized", oversized, wrote_oversized)] {
        let stderr = String::from_utf8_lossy(&r.stderr);
        assert_eq!(r.status.code(), Some(1), "{what}: an error, not a crash: {stderr}");
        assert!(!stderr.contains("panicked"), "{what}: {stderr}");
        assert!(!stderr.trim().is_empty(), "{what}: the error is reported");
        assert!(!wrote, "{what}: nothing is written");
    }
}
