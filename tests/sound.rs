//! The song player and the mixer have to give the same samples as those of the C game. The checksums
//! come from sfx/ of the C code as it was before the port.

mod scenario;

use rustrally::sound::{CLASSIC_RATE, Player, files};
use scenario::Random;
use scenario::sound::*;

const EVERY: usize = 50; // mixes for each checksum

fn act(player: &mut Player, act: Act) {
    match act {
        Act::Play { channel, sound, volume, pitch } => player.play(channel, sound, volume, pitch),
        Act::Change { channel, volume, pitch } => player.change(channel, volume, pitch),
        Act::Stop { channel } => player.stop(channel),
        Act::SetSongVolume(volume) => player.set_song_volume(volume),
        Act::SetEffectsVolume(volume) => player.set_effects_volume(volume),
        Act::SetVolume(volume) => player.set_volume(volume),
        Act::PlaySong => player.play_song(),
        Act::StopSong => player.stop_song(),
        Act::GoTo(position) => player.set_song_position(position),
        Act::Nothing => (),
    }
}

#[test]
fn the_sound_is_as_in_the_c_game() {
    for (seed, line) in include_str!("sound.golden").lines().enumerate() {
        let random = &mut Random(seed as u32);
        let mut player = Player::new(CLASSIC_RATE);
        let song = files::load_song(song_file(random));
        assert!(song.is_some());
        player.load(song, files::load_effects(effects_file(random)).unwrap());
        player.play_song();
        let mut checksum = Checksum(0);
        for (i, expected) in line.split(' ').enumerate() {
            for _ in 0..EVERY {
                let mut output = vec![0; 2 * (1 + random.next() as usize % 1500)];
                player.mix(&mut output);
                checksum.add(&output);
                act(&mut player, next_act(random));
            }
            assert_eq!(format!("{:016x}", checksum.0), expected, "song {seed} differs before mix {}", (i + 1) * EVERY);
        }
    }
}

#[test]
fn other_files_are_refused() {
    assert!(files::load_song(Vec::new()).is_none());
    assert!(files::load_song(effects_file(&mut Random(1))).is_none());
    assert!(files::load_effects(Vec::new()).is_none());
    assert!(files::load_effects(song_file(&mut Random(1))).is_none());
}

/// Whatever is cut off counts as 0.
#[test]
fn damaged_files_do_not_stop_the_game() {
    for seed in 0..200 {
        let random = &mut Random(seed);
        let (mut song, mut effects) = (song_file(random), effects_file(random));
        song.truncate(96 + random.next() as usize % song.len());
        effects.truncate(80 + random.next() as usize % effects.len());
        for _ in 0..30 {
            let place = 100 + random.next() as usize;
            if let Some(byte) = effects.get_mut(place) {
                *byte = random.next() as u8;
            }
            if let Some(byte) = song.get_mut(place) {
                *byte = random.next() as u8;
            }
        }
        let mut player = Player::new(CLASSIC_RATE);
        player.load(files::load_song(song), files::load_effects(effects).unwrap_or_default());
        player.play_song();
        for sound in 0..14 {
            player.play(sound, sound, 0x10000, 0x28000);
            player.mix(&mut [0; 2000]);
        }
    }
}
