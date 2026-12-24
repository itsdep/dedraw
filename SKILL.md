---
name: dedraw
description: 'Draws cartoons and animated videos in code, with light, brushwork, characters who act and music, and renders them to MP4. Any hero: people of every kind, animals, robots, living things, the user''s own character. Works in any style the user asks for (painted, cartoon, flat, papercut, clay, watercolor, comic, engraving, print, chalk, neon, pixel art, or one made to order) and for any purpose: cartoons, explainers, shorts, loops, animated titles and logos, greeting cards, single illustrations, a character who speaks with the user''s recorded voice, a see-through character to lay over the user''s own footage. Use this skill whenever the user wants a video, cartoon, animation, motion graphic, intro, reel, short or illustration made from scratch, or asks to "draw", "animate" or "bring to life" something, in any language ("нарисуй видео", "сделай анимацию", "мультик", "оживи моего персонажа"), even if they do not mention code. Not for cutting existing footage, and not for photorealistic AI-generated video.'
---

# dedraw

You draw the video yourself. A film is one Rust file: shapes given as lists of points, lamps that light them, people and creatures that act, music that follows the picture. The engine paints every frame, 60 a second. No other model is involved, so every line is yours to decide and to fix.

`SKILL` below means the folder this file is in.

## First time

```bash
cargo run --release --manifest-path SKILL/engine/Cargo.toml -- doctor
```

It needs `cargo` (Rust, https://rustup.rs) and `ffmpeg`. If one is missing, tell the user what it is and how large, and install it only after they agree: `rustup` with `--profile minimal` goes into the home folder without a password and takes about 600 MB, `ffmpeg` comes from the system. `cargo` may be at `~/.cargo/bin/cargo` without being on the PATH.

## What to read

First this page and `styles.md`, then think up the film (steps 1 to 4 below), and only then the rest: the beats tell you whether anybody walks, speaks or is a living thing.

| File | When |
|---|---|
| `references/styles.md` | before you choose a look |
| `references/api.md` | before the first line of code; it also has fire, smoke, blows and the signs of a cartoon (sweat, stars, hearts) |
| `references/drawing.md` | before the first drawing |
| `references/people.md` | when anybody is in the film: humans, animals (upright like people or on four legs), robots and things with a face come ready to act |
| `references/moving.md` | when they walk, run, jump or push |
| `references/world.md` | when the film happens somewhere or shows an object: twelve places (mountains, street, room, space...) and a hundred things (house, car, phone, cup, barbell...) come ready to be changed |
| `references/space.md` | when the camera goes round somebody, flies through a place, or dives into a screen |
| `references/speech.md` | when they speak, with a recording or without one: then they murmur |
| `references/sound.md` | when the film gets sound |
| `references/critic.md` | before the user sees the film |

## How to work

1. **Read the request.** Write down everything the user fixed: subject, words on screen, language, style, length, shape, mood. These are requirements; check them again at the end. Fill the gaps yourself (10-15 s, 1920x1080, or 1080x1920 for Reels, Shorts, TikTok and stories, 60 fps) and say in one line what you chose. Ask only if the subject itself is unclear.
2. **Choose the look.** The user's words come first. If they named none, choose from the subject, or show one frame in all looks and let them point.
3. **Cast it.** Who does this request need? Decide for each hero in one line: human, animal, robot, thing or a creature of your own; age, build, leg length, face, clothes, one colour, one habit. For an animal name the two or three things by which one knows it in its shadow (a sloth: long arms, three claws; not a raccoon in a cap) and look at it as small as on a phone. The hero follows from the subject: a bank card for a bank, a molar for a dentist, a grandfather for a story about memory. **New heroes for every film**: never those of the examples, never the ones from your last film unless the user asks for them back, and never `Person::new()` as it is.
   Where are they? A place and the things in it come from `world.md`; decide for each what makes it the one of this story.
4. **Write the beats** before code, one line each: `1.4 seed lands`. Every beat changes something the viewer cares about, and each one causes the next. Roll the music now (`cargo run --release --manifest-path SKILL/engine/Cargo.toml -- music` gives three ideas from dice; "Which one" in `references/sound.md` says how to choose), fix its tempo and put the beats on it. If the film claims something, find the source of every claim now and write both into `facts.md`: a sentence without a source is cheap to drop before it is drawn.
   Then go through the beats once more for what critics find in nearly every film:
   - **Follow every thing** a hero holds, drinks, throws or puts down, from shot to shot: where is it at the beginning and at the end of each? Nothing leaves a hand without going somewhere, nothing arrives without coming from somewhere, no door opens without a hand on it.
   - **The hand does it.** What moves a thing touches it at that moment, with fingers round it (`grab`, `sip`, `Gap::Held` in `references/people.md`), and it moves when they do. A weight is felt before it is held: 0.3 s of trembling, bent knees, a floor that gives way.
   - **What the joke hangs on is large**: at least a quarter of the height of the picture, nothing before it, nothing sticking out behind the head.
   - **Something new at least every second**, unless the viewer waits for the payoff. A hero who stands with his hands on his hips for two seconds is a hole. Words need time as well: a second for every two or three words, and the picture stands still for them.
   - **A joke needs a rest before and after it.** Half a second to a second in which nothing moves between what is said and what falls down: an eye that is still reading misses it. The reaction comes within a third of a second.
   - **What matters is not where nobody looks.** What the hero does not notice he does not point at; what the viewer has to notice comes in with a movement, and somebody's eyes follow it.
   - **Over a cut** everybody keeps his side, his pose, what he holds and what he has on, and the next shot is clearly nearer or further (one and a half times), or it looks like a fault.
   - **The end is an action**, not a group that stands there: the last thing happens, somebody reacts with another face **and** another pose, and one has a second to see it. A film that stops half a second after its last word has lost its joke.
   - **When time flies, everything flies but the hero**: cars, people, clouds and shadows race, and when night comes the windows and lamps go on. Hands of a clock alone look like a broken clock.
5. **Start the film** in the user's project, never in the skill folder:
   ```bash
   cargo run --release --manifest-path SKILL/engine/Cargo.toml -- new my-film 1920x1080
   ```
   `my-film/src/main.rs` is a small working film. Read it, then replace everything in it. The heroes come first: name them in `main` and look at them with `cast` from all sides before you build the film around them.
6. **Draw** one still first, at full size. What is ready you do not build again: search the tables of `references/api.md`, `people.md` and `world.md` for it first (a speech bubble with its words is `a.says`, a fire `a.fire`, an apron `who.patch`, a mug `thing("mug")`). **Room and things have as much volume as the heroes and are seen by the same eye**: tops, sides, thickness, one perspective, see "One space" in `drawing.md`. A round hero among flat things is the fault users name first. Does a stranger know every thing at first sight? Do not animate a picture that is not good yet.
7. **Look.** Open the PNG with your image tool and look at it as a stranger would. Code that runs says nothing about whether the hand is attached to the arm. Cut out faces and hands and look at them alone.
8. **Animate, then look again** at strips of consecutive drawings: `sheet out/strip.png 12 2.0 3.0` is second 2 to 3. Faults in motion sit between the key poses.
9. **Check every film, also the short ones.** `check` paints every frame and names the second and the place where a hand jerks, something pops from one frame to the next, or two pictures of the hero shine through each other, where a head is as bright as the wall behind it or cut off by the edge. A sheet does not show these, and they are what users notice first. Go through its list, look at the frames, fix, run it again; what may stay is what you wanted: a flash, a blow, a cut, rain, letters. Then **ask a critic** if the film is longer than a few seconds or has to be good. Fix what they find before the user sees anything.
10. **Render.** Give the user the path, the length, and one honest sentence about what is still weak. You cannot hear: say that you measured the sound but have not listened to it.

```bash
cd my-film
cargo run --release -- cast out/cast.png              # the heroes from all sides, if main() names them, see people.md
cargo run --release -- frame 3.2 out/frame.png        # one moment, full size
cargo run --release -- sheet out/sheet.png 12         # the whole film at a glance
cargo run --release -- looks 3.2 out/looks.png        # the same moment in all twelve looks
cargo run --release -- check                          # every frame: jerks, pops, dead time; the worst places in out/check.png. check 10 12 for some seconds
cargo run --release -- render out/video.mp4           # add --look clay to any of these
cargo run --release -- critic out/video.mp4 out/critic   # measures the finished video, cuts it up for the critic
```

With `--grey` a frame or a sheet comes without colour: does the hero stand out from the wall, the words from their board? Look at it while colours are still cheap to change, not after the last render.

While you draft: `frame 3.2 out/frame.png 0.5` is half the size and four times faster, `render out/draft.mp4 0.5 2 5` is seconds 2 to 5 at half size. `render out/loop.gif 0.5` makes a GIF, `--music song.mp3` puts the user's own music under the film. For a single illustration use `frame` and stop there.

**Over the user's own video:** a film without a background (`a.track()`, see `api.md`) renders to `out/hero.mov` or `out/hero.webm` for an editor, or straight onto the footage: `render out/video.mp4 --over their.mp4 --at 5`.

**With the user's own voice:** `render out/video.mp4 --voice me.m4a --text "exactly what is said"` in a film that uses `Talk::asked` moves lips, captions and gestures to it.

## Examples

`new` already gave you the first one. Open another only if you need what it shows, and then search for the function instead of reading the whole file: `ramen.rs` and `wind.rs` are long. Read them for how and not for what. Give every film its own characters, colours and composition; if yours looks like an example, start the drawing again.

| In `engine/examples/` | Shows |
|---|---|
| `start.rs` | what `new` copies: a set, a character made of whole drawings, letters that pop in, music |
| `ramen.rs` | a story with animals at night that loops without a seam: rain, lamps, five camera shots, a face from the front that eats, things passed from hand to hand. `cook_all` (his drawings) and `draw_cook` are the best model for a creature of your own, `Sleeve` for a sleeve that grows out of a coat |
| `wind.rs` | a story with people by day: walking, running, a jump, a joke with a pause, a street in layers, a camera that follows, music in the tempo of the steps |
| `talk.rs` | a vertical film in which somebody speaks: lips, gestures and captions from a voice, a look that changes on a word |
| `parade.rs` | eight heroes who have nothing in common: wizard, toddler, cup, fox, robot, pencil, bear, duck. How each is put together, how all of them walk in step with legs of any length, a push that runs through a row, a film that ends as a photograph |
| `people.rs` | eight different people, clothes and hats, gestures while walking, things in the hand; then six portraits at once that react to a hat flying through all of them |
| `overlay.rs` | a person without a background: walks in, greets, points at something, walks on |
| `leaf.rs` | a vertical explainer: captions, a cutaway into something invisible, a crowd of small characters, transitions |
| `orbit.rs` | a camera that goes all the way round a girl with a lantern in a wood at night: a painted distance, trees put up like stamps, light that throws shadows, a loop without a seam |
| `places.rs` | one picture: the twelve places, each with its own hour, weather and hero; a hero who floats or swims, a helmet of glass |
| `knight.rs` | what the skill can do, in 30 seconds: a request is typed and the picture obeys, looks change on the beat, a creature of its own (`paint_dragon`), a hero who climbs out of his picture and uses the cursor as a weapon |
| `voices.rs` | fourteen heroes, each with the voice that belongs to it |
| `bands.rs` | every kind of music, one after another |
| `sign.rs` | an animated title, 80 lines: letters fall, bounce and light up, each on its note |

## Rules that hold in every film

- **`draw(t)` depends on `t` alone.** Frames are painted in parallel and out of order. No counters; write `x = start + speed * t`. Scatter comes from `hash(i, k, seed)`.
- **Everything flows.** Sixty different pictures a second: give every movement `t` itself and let loose things lag behind the body. Steps (`on(t, 12.0)`) are a style and need a reason.
- **A creature you draw yourself is a drawing, not a puppet.** Every key pose is a complete new set of lines. Never turn an arm about a joint and call it a pose.
- **What stands still is painted once** (`OnceLock`, one per camera shot) and laid under the frame.
- **Words are part of the picture.** Short lines, large letters, on screen for at least 0.35 s per word and never less than 1.5 s. Measure a line with `f.width(text, size)` before you put it on a board. The edge of the picture and a camera that comes closer never cut through a word.
- **On a phone the app covers a part of the film.** At 1080x1920 keep words and faces between y 260 and 1500 and left of x 950. What lies below may go on, but nobody has to see it.
- **A comment by the user is a requirement.** Change what they named, keep what they liked, and do not switch style or characters on your own.
