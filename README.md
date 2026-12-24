<img src="media/cover.webp" width="100%" alt="The word dedraw, every letter in its own style, and a cat in sunglasses who types on a laptop">

# dedraw

**Claude draws your cartoon. Not generates: draws, stroke by stroke, in code.**

<img src="media/knight.webp" width="640" alt="A line of words and the picture that obeys it: a knight in chalk, neon and pixels, a huge dragon, a tiny one">

Say what you want to see. Claude draws the set and the characters, lights them, lets them act, writes the music, looks at its own frames, fixes what is wrong, and gives you an MP4 with sound at 60 frames a second.

## Try it

Say this to [Claude Code](https://claude.com/claude-code), in any language:

> Take the skill from https://github.com/itsdep/dedraw and draw me a cat who runs a noodle stall at night in the rain

Claude installs the skill, tells you if something is missing, and starts to draw. Next time you just ask for a cartoon.

## One sentence each

Every film here began as one sentence, given to a Claude that had nothing but this skill. Half a minute each. Turn the sound on: the music is made in code too.

*An AI fixes one button: "Done!", and behind it the house is on fire*

https://github.com/user-attachments/assets/1c2b8125-150d-4fdc-84b2-c1c584d54428

*Grandma becomes an esports champion by accident and carries the whole team*

https://github.com/user-attachments/assets/aada0c7e-2198-47f8-8265-95654940120e

*A cat bodybuilder trains a hamster, and the hamster lifts the barbell with one paw*

https://github.com/user-attachments/assets/4cb81c59-eccd-4bdc-90a4-cbf9300f005c

<details>
<summary><b>More: styles, people, places, things</b></summary>

A tap on a picture opens the moving one.

**One film in twelve styles.** Only the name of the style changes.

[![One film in twelve styles](media/styles.jpg)](media/styles.gif)

**"One more match" at 23:00, and outside it is already dawn**

[![The sun has risen, the player has not noticed](media/game.jpg)](media/game.gif)

**Eight heroes who have nothing in common**

[![A wizard, a toddler, a cup, a fox, a robot, a pencil, a bear and a duck](media/parade.jpg)](media/parade.gif)

**The camera goes round, and it stays a drawing**

[![A girl with a lantern in a wood at night](media/orbit.jpg)](media/orbit.gif)

**People, wind, noodles**

[![People with moods and gestures](media/people.jpg)](media/people.gif)
[![The wind takes a drawing away](media/wind.jpg)](media/wind.gif)
[![A cat cooks noodles](media/ramen.jpg)](media/ramen.gif)

**A host who speaks with your voice, a vertical explainer, an animated sign**

[![A drawn host speaks and turns into paper, chalk, neon and pixels](media/talk.jpg)](media/talk.gif)
[![Why leaves turn yellow](media/leaf.jpg)](media/leaf.gif)
[![A neon sign](media/sign.jpg)](media/sign.gif)

**Twelve places, and a hundred things that come ready**

[![Twelve places, each at its own hour with its own hero](media/places.jpg)](media/places.jpg)
[![A sheet with a hundred things, from a birch to a firework](media/things.jpg)](media/things.jpg)

</details>

## What it does

- **Any style.** Twelve built in: painted, cartoon, flat, papercut, clay, watercolor, comic, engraving, print, chalk, neon, pixel. Or describe your own.
- **Any hero.** People, animals upright or on four legs, robots, things with a face: a cup, a pencil, your product. All of them walk, wave, wear clothes and speak. Every film gets its own.
- **They speak with your voice.** Give a recording and its text: lips, gestures and captions find every word, on your computer.
- **Over your own footage.** Characters without a background as `.mov` or `.webm`, or laid straight onto your video.
- **Music included.** Eleven kinds, from a saloon piano to an 8-bit console, from lo-fi for a rainy night to brass with a choir. Rain, steps and knocks as well, all made in code: no samples, no licences. Or bring your own track.
- **Everybody has a voice.** A robot rings, a bear growls, a granny trembles: fourteen ways to murmur a text when nobody has recorded it, with the lips in time.
- **It checks itself.** It goes through every frame for jerks and faults, and can ask a second Claude for criticism before you see anything.
- **It stays yours.** A film is code: say "make the cat ginger", and the cat turns ginger and nothing else moves. No API keys, no video model, no cloud.

What it cannot do is photorealism. For that take a video generator.

## Install by hand

You need [Claude Code](https://claude.com/claude-code), [Rust](https://rustup.rs) and [ffmpeg](https://ffmpeg.org/download.html). Linux, macOS or Windows.

```bash
npx skills add itsdep/dedraw -g -a claude-code
cargo run --release --manifest-path ~/.claude/skills/dedraw/engine/Cargo.toml -- doctor
```

On Windows type this in Git Bash. `doctor` says what is missing. Then start Claude Code in any folder and ask for a cartoon. To update: `npx skills update dedraw -g`.

No Node.js? Then take it with git, and update with `git pull` in that folder:

```bash
git clone --depth 1 https://github.com/itsdep/dedraw ~/.claude/skills/dedraw
```

Or as a plugin, typed inside Claude Code:

```
/plugin install dedraw --marketplace itsdep/dedraw
```

## For Claude

Somebody gave you this link and wants something drawn? Do this:

1. Install the skill with the first two commands above, adding `-y` to the first one. No `npx`? Use `git clone`. If the skill is already there, update it.
2. If `cargo` or `ffmpeg` is missing, say so and ask before you install them.
3. Read `~/.claude/skills/dedraw/SKILL.md` now and follow it. No restart is needed: from the next session on the skill is found by itself.
4. Make the film in the user's folder, never inside the skill.

## Good to know

- Half a minute of Full HD at 60 frames a second renders in 3 to 7 minutes on a desktop with 12 threads. For the button and the grandma Claude worked 40 and 30 minutes until the first complete version.
- Claude cannot hear the soundtrack it writes. You can, so tell it.
- Arabic, Hebrew and Indic scripts are not shaped correctly yet.
- Built with Claude Opus 5.6.

Something broke or looks wrong? Open an issue with your request and a frame.

<details>
<summary>The engine without Claude</summary>

Plain Rust without dependencies. What a film can use is in [references/api.md](references/api.md).

```bash
cd engine
cargo run --release --example wind -- render wind.mp4
cargo run --release --example ramen -- render ramen-clay.mp4 --look clay
cargo run --release --example overlay -- render out.mp4 --over my-video.mp4 --at 5
cargo run --release --example talk -- render talk.mp4 --voice me.m4a --text "What I say in it"
cargo run --release -- new ../my-film 1080x1920
```

</details>

MIT licence.
