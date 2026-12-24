# Speech

For heroes of the engine (`people.md`), of every kind, with the voice of the user or with a murmur.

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
| only a text | `Talk::words(text, seconds)`, 0 is the usual pace, for a film one reads. `.mumble(215.0)` gives it a murmured voice, 125 a man, 215 a woman, 290 a child: no words, every syllable where the lips are, as people in games talk |

`Talk::asked("text")` lets the film take both from the command line: `render out.mp4 --voice me.m4a --text "What I say"`. The recording must be clean, without music under it. If the voice does not begin with the film, use `t - START` everywhere and `s.voice(talk(), START)`.

- **One gesture for a phrase**, there with its first loud syllable: `talk().phrases` holds from when to when each one goes. Between them a hold.
- A free hand rests on something or leaves the picture. It does not hang beside a person who talks.
- Captions above the head or under the chin, never over the face; the word that is spoken now in another colour. `examples/talk.rs` has all of this, ready to be taken apart.
