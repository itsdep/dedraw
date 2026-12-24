# Sound

Everything is played by the engine: strings, piano, wood, brass, a choir, synthesizers, an old game console, drums, a room around them. Nothing is a sample, so nothing needs a licence. You cannot hear it. Keep it simple, take it from the picture, and tell the user that you measured the sound but did not listen.

```rust
|| {
    let mut s = Sound::new(END);
    s.band(Feel::Synth, 0.0, 104.0, "F#m D A E | Bm+E F#m", 0.9);
    s.tune(Voice::Flute, 0.0, 104.0, "C#5:1.5 F#5:.5 A5:2 | -:1 G#5:.5 F#5:.5 E5:2", 0.8);
    s.foot(LAND, 0.6, 0.9, 0.2);
    Some(s)
}
```

## Start from the picture

1. Choose the tempo from what moves: one walking step a beat, one cut a bar. `const BEAT: f32 = 60.0 / 100.0;`
2. Write the moments of the film as beats (`const LAND: f32 = 6.0 * BEAT;`) and use the same constants for picture and sound. A blow and its sound may be 60 ms apart, not more.
3. The music may stop. Two beats of silence before the joke are stronger than any chord; a bar can be cut short with `D7:2`, and `-:2` in a row of chords is two beats without the band: `"G C D7:2 -:2 G"`.
4. End on the first chord of the key, on the beat of the last picture, and let it ring for a second.
5. A loop has no end: `Sound::around(LOOP)` instead of `Sound::new` carries what still rings over to the beginning. Make the loop a whole number of bars.

## Band

`s.band(feel, start, bpm, chords, how loud)` plays a complete accompaniment, one chord a bar of four beats, and returns the second when it ends.

| `Feel` | What plays | Good for | Tempo |
|---|---|---|---|
| `Chip` | an old game console: beeps, a stepping bass, noise for drums | games, pixels, a computer at work | 130-170 |
| `Synth` | analog bass, wide chords, the big snare of the eighties | neon, a city at night, robots, cars | 90-115 |
| `Beat` | a deep bass that is a drum, claps, stumbling hats, few keys | a cool hero, memes, showing off | 75-95 |
| `Saloon` | a piano out of tune, brushes | silent film, slapstick, a silly chase, the west | 150-190 |
| `Tension` | a low drone, a clock, a heart, one wrong note | horror, a secret, waiting | 60-85 |
| `Epic` | brass, choir, kettledrums, galloping bows | battle, a huge entrance | 110-140 |
| `Lofi` | electric piano, lazy drums | rain, night, work | 70-85 |
| `Calm` | slow piano, bowed strings | tenderness, memory | 60-80 |
| `Dream` | music box over strings | dreams, small things | 70-95 |
| `Stroll` | picked guitar, double bass, brushes | a walk, a good day | 90-115 |
| `Chase` | plucked strings, running bass, drums | sneaking, a race | 130-160 |

`cargo run --release --manifest-path SKILL/engine/Cargo.toml --example bands -- sound bands.wav` writes all of them into one file in a few seconds, for a user who wants to choose by ear; `--example voices` does the same for the voices. In your own film `cargo run --release -- sound out/sound.wav` gives only the sound.

### Which one

Films by different people must not all sound alike, and your first idea is everybody's first idea. So it comes from dice:

```bash
cargo run --release --manifest-path SKILL/engine/Cargo.toml -- music
```

It prints three proposals: a feel, a tempo, a row of chords in some key, an instrument for the tune. Every call gives others.

1. **Take the one of the three that can be made to fit the scene and the style**, not the one that is nearest to what you had in mind. Nearly everything fits a joke: a duck in a bank with `Synth`, with `Saloon`, with `Calm` are three different good films. Roll again only if all three work against the story, a `Chase` under a funeral.
2. Change tempo and chords as the picture needs, stay near them. The first six of the table are each played in three ways, and the way comes from the chords and the tempo.
3. The user's wish goes before the dice: "sad piano" is `Calm`, "like an old game" is `Chip`.
4. A film may change its feel once, where the story turns. Usually it does not need to. It may also do without music: a small scene on its noises alone, with a wind or a room under them.

Chords: `G`, `Em7`, `Cmaj7`, `D/F#`, `Bb`, `Fadd9`, `Bdim`. Two in one bar: `Am7+D7`. Safe rows: `G D/F# Em7 Cmaj7` (warm), `Am9 Fmaj7 C G` (evening), `Dm Bb F C` (serious), `C Am F G` (simple), `F#m D A E` (neon), `Em7 Am7 B7` (cool), `Dm Dm Bb A7` (danger), `C C7 F G7` (silent film). They are roads, not melodies: put them into another key.

## Tune

`s.tune(voice, start, bpm, notes, how loud)`: note, colon, length in beats; `-` is a rest; `|` is only for your eyes. Voices: `Guitar`, `Pizz`, `Bass`, `Piano`, `Rhodes`, `Strings`, `Flute`, `Clarinet`, `MusicBox`, `Honky` (the saloon piano), `Brass`, `Choir`, `Synth`, `Chip`, and for the bottom `Sub` and `ChipBass`.

- Five to nine notes that one can hum, then the same again with another end. Long notes are notes of the chord.
- Leave air: a melody that never rests is noise. When somebody acts, the melody waits.
- Between G4 and C6. Small steps, one leap for each phrase.
- Give a character an instrument, not only a tune.

Single notes: `s.play(Voice::Rhodes, at, "A4", seconds, how loud, side)`. Held strings that grow before something happens: `s.swell(at, seconds, "G3 D4 B4", 0.5)`.

## Noises

The time always comes first, `gain` is the loudness, `side` runs from -1 (left) to 1.

| | |
|---|---|
| `foot(at, hard, gain, side)` | a step: `hard` 0 is grass, 1 stone |
| `knock(at, hz, gain)`, `drop(at, from_hz, to_hz, long, gain)` | wood and dishes; pops, drops, jumps |
| `slap(at, gain, side)`, `rustle(at, long, gain, side)` | a flat hit; paper and leaves |
| `crash(at, iron, gain, side)`, `clang(at, hz, long, gain, side)` | something heavy comes down: `iron` 0 a sack, 1 a barbell; iron that rings: 240 Hz a plate, 700 a pan, 2400 a coin |
| `whistle(at, long, hz, gain, side)`, `beep(at, hz, long, gain, side)` | a coach (2800 Hz); a message, an alarm clock, a game |
| `slide(at, long, gain, side, \|u\| hz)` | a tone that slides: a slide whistle, a groan, a long fall. `u` runs from 0 to 1 |
| `crunch(at, gain, side)` | something hard between the teeth |
| `keys(at, long, quick, gain, side)`, `crackle(at, long, gain, side)` | somebody types, `quick` strokes a second; a fire |
| `whoosh(at, long, from_hz, to_hz, gain, [side, side])` | something flies past |
| `wind(at, long, gain)`, `rain(at, long, gain)`, `hiss(at, long, bright, gain, seed)` | for a whole scene; steam, frying |
| `kick`, `snare`, `brush_drum`, `shaker`, `hat`, `clap`, `gated`, `boom`, `cymbal` `(at, how loud)` | single drums. `gated` is the snare of the eighties, `boom` a deep one, `cymbal` a crash that rings |
| `timpani(at, "D2", how loud)`, `chip_drum(at, kind, how loud)` | a kettledrum on a note; the drums of a console: 0 low, 1 snare, 2 hat |
| `make(at, long, side, room, \|t, i\| ...)` | your own wave |

Numbers from the films in `engine/examples`:

| You see | |
|---|---|
| a bowl or a cup comes down on wood | `knock(t, 330.0, 0.5); knock(t + 0.012, 1240.0, 0.12)` |
| chopsticks, a spoon, a pen fall | `knock(t, 1500.0, 0.2); knock(t + 0.06, 1820.0, 0.14)` |
| a sip | `whoosh(t, 0.3, 1100.0, 2600.0, 0.3, [0.1, 0.1])`, then a swallow `drop(t + 0.35, 330.0, 170.0, 0.11, 0.34)` |
| something is poured | `hiss(t, 0.36, 0.35, 0.16, 11)` |
| something pops up, a letter jumps out | `drop(t, 300.0, 640.0, 0.1, 0.5)` |
| something soft lands | `drop(t, 440.0, 190.0, 0.16, 0.8)` |
| somebody heavy lands, two bump into each other | `drop(t, 180.0, 70.0, 0.22, 0.9)`, with it `slap(t, 0.8, 0.0)` |
| somebody turns, gets up, puts on a coat | `rustle(t, 0.3, 0.16, 0.0)` |
| somebody lifts too much | `slide(t, 0.8, 0.6, 0.0, \|u\| 120.0 + 130.0 * u)`, up: `clang(t + 0.8, 520.0, 0.2, 0.2, 0.0)` |
| somebody falls from high up | `slide(t, 0.8, 0.7, 0.0, \|u\| 760.0 - 560.0 * u * u)`, then `crash(t + 0.8, 0.0, 0.8, 0.0)` |
| a siren far away | `for i in 0..4 { slide(t + 0.7 * i as f32, 0.7, 0.3, 0.6, \|u\| if u < 0.5 { 660.0 } else { 880.0 }) }` |
| a message arrives | `beep(t, 880.0, 0.07, 0.4, 0.0); beep(t + 0.09, 1318.0, 0.14, 0.4, 0.0)` |
| a key, a button | `knock(t, 1800.0 + 60.0 * n as f32, 0.12)`, never two alike |
| a watch, a clock | `knock(t, 2300.0, 0.1)`, half a second later `1900.0` |

Only what one sees may be heard, and not all of it: three noises that matter are better than fifteen.

## A voice

`s.voice(&talk, at)` puts in what somebody has recorded, or a murmur if the talk was given one: `Talk::words("Hello!", 0.0).murmur(&who.throat())`. Without `.murmur` a text is silent (`speech.md`). Call it after the music and before the noises: it brings the voice to the front and takes the music down while somebody speaks. Under a voice a band without a tune is enough.

## Loudness

You cannot hear whether the noises drown in the music, but you can measure it. Build each layer alone (band, drums, tune, noises) and print `sound.level()`: tune and drums within 3 of each other, the band 2 below them, noises 2 to 5 below the band. The whole goes to -14 by itself. A layer that is too loud is not mended note by note: give each its own `Sound` and put them together with `s.lay(&noises, 0.7)` (0.5 is 6 dB less).

The engine brings the film to -14 LUFS, what YouTube, TikTok and Instagram play at, with peaks below -1 dBFS. `critic video.mp4` measures the finished file and says whether the loud sounds meet the jumps of the picture. A film with only a few single sounds stays quieter on purpose. The user's own track (`--music`) is taken as it is.

If the user does not like the music, ask for one song or film it should feel like, take tempo, feel and instruments from that, never the melody.
