//! Write the soundcard's output directly to mono PCM WAV, with no processing.
use super::{
    songs::{LENGTH_MS, SONGS},
    voice::LINES,
};
use burrowkit::{Burrowtone, SAMPLE_RATE};
use std::{
    fs,
    io::{self, BufWriter, Write},
    path::Path,
};

pub const FRAMES: usize = (SAMPLE_RATE * LENGTH_MS / 1000) as usize;

pub fn export(directory: &Path) -> io::Result<()> {
    fs::create_dir_all(directory)?;
    for song in SONGS.iter() {
        let (sound, mixer) = Burrowtone::offline();
        assert!(sound.sequence(&song.notes));
        let filename = song.title.to_ascii_lowercase().replace(' ', "-") + ".wav";
        write_wav(&directory.join(filename), mixer, FRAMES)?;
    }
    for line in LINES.iter() {
        let (sound, mixer) = Burrowtone::offline();
        assert!(line.play(&sound));
        write_wav(&directory.join(line.filename), mixer, line.pcm.len())?;
    }
    let (sound, mixer) = Burrowtone::offline();
    assert!(bitburrow::announce(&sound));
    write_wav(
        &directory.join("bitburrow-virtual-console.wav"),
        mixer,
        bitburrow::announcement_frames(),
    )
}

fn write_wav(path: &Path, mixer: impl Iterator<Item = f32>, frames: usize) -> io::Result<()> {
    let mut out = BufWriter::new(fs::File::create(path)?);
    let size = frames as u32 * 2;
    out.write_all(b"RIFF")?;
    out.write_all(&(size + 36).to_le_bytes())?;
    out.write_all(b"WAVEfmt \x10\0\0\0\x01\0\x01\0")?;
    out.write_all(&SAMPLE_RATE.to_le_bytes())?;
    out.write_all(&(SAMPLE_RATE * 2).to_le_bytes())?;
    out.write_all(b"\x02\0\x10\0data")?;
    out.write_all(&size.to_le_bytes())?;
    for frame in mixer.take(frames) {
        out.write_all(&((frame * 32767.).round() as i16).to_le_bytes())?;
    }
    out.flush()?;
    println!("{}", path.display());
    Ok(())
}
