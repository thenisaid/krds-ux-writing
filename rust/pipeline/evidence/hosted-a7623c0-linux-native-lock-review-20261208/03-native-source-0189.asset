use flate2::{Compression, write::ZlibEncoder};
use std::io::Write;

fn chunk(kind: &[u8; 4], data: &[u8], out: &mut Vec<u8>) -> Result<(), String> {
    let length = u32::try_from(data.len()).map_err(|_| "RangeError: PNG chunk is too large")?;
    out.extend_from_slice(&length.to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let mut crc = crc32fast::Hasher::new();
    crc.update(kind);
    crc.update(data);
    out.extend_from_slice(&crc.finalize().to_be_bytes());
    Ok(())
}
pub fn create_png(size: u32) -> Result<Vec<u8>, String> {
    let size = usize::try_from(size).map_err(|_| "RangeError: invalid icon size")?;
    let stride = size
        .checked_mul(3)
        .and_then(|x| x.checked_add(1))
        .ok_or("RangeError: invalid icon size")?;
    let bytes = stride
        .checked_mul(size)
        .ok_or("RangeError: invalid icon size")?;
    let mut raw = Vec::new();
    raw.try_reserve_exact(bytes)
        .map_err(|_| "RangeError: invalid icon size")?;
    raw.resize(bytes, 0);
    let padding = 2usize.max((size as f64 * 0.15).floor() as usize);
    let inner = size as isize - 2 * padding as isize;
    let stem = 1isize.max((inner as f64 * 0.22).floor() as isize);
    let mid = (inner as f64 * 0.5).floor() as isize;
    let thickness = 1isize.max((inner as f64 * 0.18).floor() as isize);
    for y in 0..size {
        for x in 0..size {
            let lx = x as isize - padding as isize;
            let ly = y as isize - padding as isize;
            let white = lx >= 0
                && lx < inner
                && ly >= 0
                && ly < inner
                && (lx < stem
                    || if ly < mid {
                        ((lx - stem) - (mid - ly)).abs() < thickness
                    } else {
                        ((lx - stem) - (ly - mid)).abs() < thickness
                    });
            raw[y * stride + 1 + x * 3..y * stride + 4 + x * 3].copy_from_slice(if white {
                &[255, 255, 255]
            } else {
                &[37, 110, 244]
            });
        }
    }
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(&raw).map_err(|e| e.to_string())?;
    let compressed = encoder.finish().map_err(|e| e.to_string())?;
    let mut ihdr = [0u8; 13];
    ihdr[..4].copy_from_slice(&(size as u32).to_be_bytes());
    ihdr[4..8].copy_from_slice(&(size as u32).to_be_bytes());
    ihdr[8] = 8;
    ihdr[9] = 2;
    let mut out = vec![137, 80, 78, 71, 13, 10, 26, 10];
    chunk(b"IHDR", &ihdr, &mut out)?;
    chunk(b"IDAT", &compressed, &mut out)?;
    chunk(b"IEND", &[], &mut out)?;
    Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn png_has_expected_signature_and_dimensions() {
        for size in [0, 1, 2, 16, 48, 128] {
            let png = create_png(size).unwrap();
            assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
            assert_eq!(&png[16..20], &size.to_be_bytes());
        }
    }
}
