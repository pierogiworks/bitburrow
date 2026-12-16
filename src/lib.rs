//! Console audio shared by the launcher and the soundcard example.
use burrowkit::{Burrowtone, Priority, Sample};
use std::sync::LazyLock;

// Split the announcement at word boundaries. The room echo continues across
// clips, so play them back to back on one channel. Signed 16-bit LE at 44.1 kHz.
const WORDS: [&[u8]; 3] = [
    include_bytes!("../assets/announcer/bitburrow.pcm"),
    include_bytes!("../assets/announcer/virtual.pcm"),
    include_bytes!("../assets/announcer/console.pcm"),
];

pub fn announcement_frames() -> usize {
    WORDS.iter().map(|bytes| bytes.len() / 2).sum()
}

/// Queue “Bitburrow, virtual console” on a single Burrowtone sample voice.
pub fn announce(sound: &Burrowtone) -> bool {
    static PCM: LazyLock<[Vec<i16>; 3]> = LazyLock::new(|| {
        WORDS.map(|bytes| {
            let (frames, remainder) = bytes.as_chunks::<2>();
            assert!(remainder.is_empty());
            frames.iter().copied().map(i16::from_le_bytes).collect()
        })
    });
    static CLIPS: LazyLock<[Sample; 3]> =
        LazyLock::new(|| std::array::from_fn(|i| Sample::new(&PCM[i]).unwrap()));
    sound.sample_chain(&*CLIPS, Priority::High)
}

#[test]
fn announcer_plays_every_word_on_one_channel() {
    let (sound, mut mixer) = Burrowtone::offline();
    assert!(announce(&sound));
    for word in WORDS {
        let count = word.len() / 2;
        assert!((1..=burrowkit::SAMPLE_RATE as usize).contains(&count));
        let mut peak = 0.0_f32;
        for &pair in word.as_chunks::<2>().0 {
            let frame = mixer.next().unwrap();
            assert_eq!(frame, f32::from(i16::from_le_bytes(pair)) / 32768. * 0.12);
            peak = peak.max(frame.abs());
        }
        assert!(peak > 0.05);
    }
    assert!(mixer.take(4410).all(|x| x == 0.));
}
