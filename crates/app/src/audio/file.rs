//! Audio and video files as the decoder needs them.
//!
//! The MP4 reader refuses a whole file when one byte of the sound
//! description (`predefined` of the SL descriptor) is not 2, although it
//! never uses it. Some phones and WhatsApp write 0 there. [`SoundFile`]
//! hands that byte out as 2; the file on disk stays untouched.

use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};

/// File for the decoder, see the module description.
pub struct SoundFile {
    file: BufReader<File>,
    pos: u64,
    /// Positions of the bytes read as [`PREDEFINED_MP4`].
    fixes: Vec<u64>,
}

const PREDEFINED_MP4: u8 = 2;
/// Larger sound descriptions are not real (damaged file).
const MAX_STSD: u64 = 1 << 20;

impl SoundFile {
    pub fn open(path: &str) -> std::io::Result<(Self, u64)> {
        let mut file = File::open(path)?;
        let len = file.metadata()?.len();
        let mut fixes = Vec::new();
        // (a file that is not an MP4 has none)
        let _ = sound_descriptions(&mut file, 0, len, 0, &mut fixes);
        file.seek(SeekFrom::Start(0))?;
        let file = Self {
            file: BufReader::new(file),
            pos: 0,
            fixes,
        };
        Ok((file, len))
    }
}

impl Read for SoundFile {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.file.read(buf)?;
        for f in &self.fixes {
            if let Some(i) = f.checked_sub(self.pos).filter(|i| *i < n as u64) {
                buf[i as usize] = PREDEFINED_MP4;
            }
        }
        self.pos += n as u64;
        Ok(n)
    }
}

impl Seek for SoundFile {
    fn seek(&mut self, to: SeekFrom) -> std::io::Result<u64> {
        self.pos = self.file.seek(to)?;
        Ok(self.pos)
    }
}

/// Walk the boxes from `at` to `end` down to the sound descriptions.
fn sound_descriptions(
    f: &mut File,
    mut at: u64,
    end: u64,
    depth: usize,
    fixes: &mut Vec<u64>,
) -> std::io::Result<()> {
    const PATH: [&[u8; 4]; 6] = [b"moov", b"trak", b"mdia", b"minf", b"stbl", b"stsd"];
    while at + 8 <= end {
        f.seek(SeekFrom::Start(at))?;
        let mut head = [0u8; 8];
        f.read_exact(&mut head)?;
        let mut size = u64::from(u32::from_be_bytes([head[0], head[1], head[2], head[3]]));
        let mut body = at + 8;
        if size == 1 {
            let mut long = [0u8; 8];
            f.read_exact(&mut long)?;
            size = u64::from_be_bytes(long);
            body += 8;
        } else if size == 0 {
            size = end - at;
        }
        let Some(next) = at.checked_add(size).filter(|n| *n >= body && *n <= end) else {
            return Ok(());
        };
        if head[4..8] == PATH[depth][..] {
            if depth + 1 < PATH.len() {
                sound_descriptions(f, body, next, depth + 1, fixes)?;
            } else if next - body <= MAX_STSD {
                f.seek(SeekFrom::Start(body))?;
                let mut data = vec![0u8; (next - body) as usize];
                f.read_exact(&mut data)?;
                fixes.extend(wrong_predefined(&data).map(|i| body + i as u64));
            }
        }
        at = next;
    }
    Ok(())
}

/// Position of the `predefined` byte in a sound description, if it is wrong.
fn wrong_predefined(stsd: &[u8]) -> Option<usize> {
    const ES: u8 = 3;
    const SL: u8 = 6;
    // name of the box, then version and flags
    let mut at = stsd.windows(4).position(|w| w == b"esds")? + 8;
    let (tag, body, end) = descriptor(stsd, at)?;
    if tag != ES {
        return None;
    }
    let flags = *stsd.get(body + 2)?;
    at = body + 3;
    if flags & 0x80 != 0 {
        at += 2;
    }
    if flags & 0x40 != 0 {
        at += 1 + usize::from(*stsd.get(at)?);
    }
    if flags & 0x20 != 0 {
        at += 2;
    }
    while at < end {
        let (tag, body, next) = descriptor(stsd, at)?;
        if tag == SL {
            return (*stsd.get(body)? != PREDEFINED_MP4 && next > body).then_some(body);
        }
        at = next;
    }
    None
}

/// Tag, start and end of the content of the descriptor at `at`.
fn descriptor(d: &[u8], mut at: usize) -> Option<(u8, usize, usize)> {
    let tag = *d.get(at)?;
    at += 1;
    let mut len = 0usize;
    for _ in 0..4 {
        let b = *d.get(at)?;
        at += 1;
        len = len << 7 | usize::from(b & 0x7f);
        if b & 0x80 == 0 {
            break;
        }
    }
    let end = at.checked_add(len).filter(|e| *e <= d.len())?;
    Some((tag, at, end))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boxed(name: &[u8; 4], body: &[u8]) -> Vec<u8> {
        let mut b = ((body.len() + 8) as u32).to_be_bytes().to_vec();
        b.extend(name);
        b.extend(body);
        b
    }

    /// Sound description as WhatsApp writes it (`predefined` = 0).
    fn mp4(predefined: u8) -> Vec<u8> {
        let mut es = vec![0, 0, 0, 0];
        es.extend([3, 0x80, 0x80, 0x80, 35, 0, 0, 0]);
        es.extend([4, 0x80, 0x80, 0x80, 20, 0x40, 0x16, 0, 0, 0]);
        es.extend([0, 0, 0xf6, 0x79, 0, 0, 0, 0]);
        es.extend([5, 0x80, 0x80, 0x80, 2, 0x12, 0x10]);
        es.extend([6, 0x80, 0x80, 0x80, 1, predefined]);
        es[8] = (es.len() - 9) as u8;
        let mut entry = vec![0u8; 28];
        entry.extend(boxed(b"esds", &es));
        let mut stsd = vec![0, 0, 0, 0, 0, 0, 0, 1];
        stsd.extend(boxed(b"mp4a", &entry));
        let mut inner = boxed(b"stsd", &stsd);
        for name in [b"stbl", b"minf", b"mdia", b"trak", b"moov"] {
            // something else comes first
            let mut body = boxed(b"free", &[0; 5]);
            body.extend(inner);
            inner = boxed(name, &body);
        }
        let mut out = boxed(b"ftyp", b"mp42");
        out.extend(inner);
        out.extend(boxed(b"mdat", &[0; 32]));
        out
    }

    fn read(name: &str, data: &[u8]) -> Vec<u8> {
        let path = std::env::temp_dir().join(name);
        std::fs::write(&path, data).unwrap();
        let (mut f, len) = SoundFile::open(&path.to_string_lossy()).unwrap();
        assert_eq!(len, data.len() as u64);
        // in small pieces, after a jump: the position has to be right
        f.seek(SeekFrom::Start(3)).unwrap();
        f.seek(SeekFrom::Current(-3)).unwrap();
        let mut out = Vec::new();
        let mut buf = [0u8; 7];
        loop {
            match f.read(&mut buf).unwrap() {
                0 => break,
                n => out.extend(&buf[..n]),
            }
        }
        let _ = std::fs::remove_file(path);
        out
    }

    #[test]
    fn the_unusual_byte_is_read_as_usual() {
        assert_eq!(read("dmxcraft_sl0.mp4", &mp4(0)), mp4(2));
        assert_eq!(read("dmxcraft_sl2.mp4", &mp4(2)), mp4(2));
    }

    #[test]
    fn other_and_damaged_files_are_read_as_they_are() {
        let text = b"RIFF....WAVEfmt something esds".to_vec();
        assert_eq!(read("dmxcraft_sl.wav", &text), text);
        let whole = mp4(0);
        for cut in (0..whole.len()).step_by(9) {
            let part = &whole[..cut];
            assert_eq!(read("dmxcraft_slcut.mp4", part).len(), cut);
        }
    }
}
