# Speech

For heroes of the engine (`people.md`) and those you draw on its bones (`bodies.md`), with the voice of the user or with a murmur.

```rust
static TALK: OnceLock<Talk> = OnceLock::new();
fn talk() -> &'static Talk {
    // the user's recording and exactly what is said in it: lips, captions and gestures get their times from it
    TALK.get_or_init(|| Talk::read("voice.m4a", "Hi! I am a drawing. Give me your voice."))
}
fn act(t: f32) -> Pose {
    talk().on(play(&keys(), t).alive(t, 0.0), t)            // lips, small nods and brows over what the body does
}
let cat = talk().when("drawing");                           // the second at which the word begins: put the picture there
if let Some(l) = talk().line(t, 24) { ... }                 // caption with about 24 letters: l.words are (from, to, word)
s.voice(talk(), 0.0);                                       // after the music, before the noises: the music steps back
```

| You have | Take |
|---|---|
| a recording and its text | `Talk::read(file, text)`. Every word is found within about 0.04 s. Text and voice have to say the same: write numbers as words |
| only a recording | `Talk::listen(file)`: lips move, but no captions and no `when` |
| only a text | `Talk::words(text, seconds)`, 0 is the usual pace. Alone it is silent, for a film whose words are read and not heard. `.murmur(&who.throat())` lets the hero murmur it: no words, every syllable where the lips are, as people in games talk |

## A murmur for everybody

`who.throat()` chooses from the figure: a robot rings, a bear growls, a mouse squeaks, a duck quacks, an owl whistles, a child is high, the old tremble; a human with `lashes` and without a beard, stubble or a strong jaw is a woman. The colours move the pitch a little, so two men are not quite alike. `ghost` never comes by itself. Take one yourself and change it:

```rust
let boss = Throat { pitch: 95.0, tune: 0.5, ..Throat::man() };
Talk::words("You are late.", 0.0).murmur(&boss)
```

Ready: `man`, `woman`, `child`, `old_man`, `old_woman`, `robot`, `droid` (only beeps), `giant`, `bear`, `cat`, `mouse`, `duck`, `bird` (whistles), `ghost`. What makes a voice: `pitch` in Hz, `size` of the mouth (1 a man, 0.55 a mouse), `tune` (0 on one note, 2 excited), and from 0 to 1 `breath` (a whisper), `rough`, `shake`, `metal`, `nose`, `whistle`; `seed` for another melody. `examples/voices.rs` lets all of them speak.

- Two who talk to each other differ by a quarter of the pitch or more (95 and 125 Hz), or in character: listen to the numbers, `who.throat().pitch`. Every line is a `Talk` of its own, and `s.voice` is called in the order in which the lines are spoken: each call takes down everything that is already in the sound, the other voice too. Nobody starts before the other has finished.
- "Let them talk" without a recording means a murmur, also when the computer has a speech synthesizer: `espeak` and its kind sound like a lift, whatever the hero. Real words come from the user's recording, or from a synthesizer only if the user asks for one.
- A murmur does not carry the joke: the words stand in a caption. A hero who says one word needs no caption if the picture says it.
- `.mumble(125.0)` is the short form: a plain voice, only the pitch is yours.

`Talk::asked("text").murmur(&who.throat())` lets the film take both from the command line: `render out.mp4 --voice me.m4a --text "What I say"`. With a recording the murmur is left out, without one the hero murmurs. The recording must be clean, without music under it. If the voice does not begin with the film, use `t - START` everywhere and `s.voice(talk(), START)`.

- **One gesture for a phrase**, there with its first loud syllable: `talk().phrases` holds from when to when each one goes. Between them a hold.
- A free hand rests on something or leaves the picture. It does not hang beside a person who talks.
- Captions above the head or under the chin, never over the face; the word that is spoken now in another colour. `examples/talk.rs` has all of this, ready to be taken apart.
