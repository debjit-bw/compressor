use indicatif::{ProgressBar, ProgressStyle};
use std::fs::File;
use std::fs::metadata;
use std::io::{BufRead, BufReader, BufWriter, Read, Write};
use zstd::stream::read::Decoder;
use zstd::stream::write::Encoder;

fn compress_zstd(input: &str, output: &str, level: i32) -> std::io::Result<()> {
    let input_file = File::open(input)?;
    let file_size = metadata(input)?.len(); // Get file size in bytes
    let reader = BufReader::new(&input_file);
    let writer = BufWriter::new(File::create(output)?);
    let mut encoder = Encoder::new(writer, level)?;

    let pb = ProgressBar::new(file_size);
    pb.set_style(ProgressStyle::default_bar()
        .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta})")
        .unwrap()
        .progress_chars("=>-"));

    for line in reader.lines() {
        let line = line?;
        writeln!(encoder, "{}", line)?;
        pb.inc(line.len() as u64 + 1); // Include newline
    }

    encoder.finish()?;
    pb.finish_with_message("Compression complete");
    Ok(())
}

fn decompress_zstd(input_path: &str, output_path: &str) -> std::io::Result<()> {
    let input_file = File::open(input_path)?;
    let input_size = metadata(input_path)?.len();
    let reader = BufReader::new(input_file);
    let mut decoder = Decoder::new(reader)?;

    let pb = ProgressBar::new(input_size);
    pb.set_style(ProgressStyle::default_bar()
        .template("{spinner:.green} [{elapsed_precise}] [{bar:40.magenta/blue}] {bytes}/{total_bytes} ({eta})")
        .unwrap()
        .progress_chars("=>-"));

    let mut output_file = BufWriter::new(File::create(output_path)?);
    let mut buffer = [0u8; 8192];
    loop {
        let bytes_read = decoder.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        output_file.write_all(&buffer[..bytes_read])?;
        pb.inc(bytes_read as u64);
    }

    pb.finish_with_message("Decompression complete");
    Ok(())
}

fn compress() {
    let file = "/Users/debjit/Drawer/gnosis/reth-init-state/gnosis/state_at_26478650.jsonl";
    let level = 15; // Compression level
    // format output file like "compressed_{level}.jsonl.zst"
    let output = format!("compressed_{}.jsonl.zst", level);

    if let Err(e) = compress_zstd(file, output.as_str(), level) {
        eprintln!("Error compressing file: {}", e);
    } else {
        println!("File compressed successfully to {}", output);
    }
}

fn decompress() {
    let input = "compressed_15.jsonl.zst";
    let output = "gc_decompressed.jsonl";

    if let Err(e) = decompress_zstd(input, output) {
        eprintln!("Error decompressing file: {}", e);
    } else {
        println!("File decompressed successfully to {}", output);
    }
}

fn main() {
    // Call the compress function
    compress();
    // Call the decompress function
    decompress();
}
