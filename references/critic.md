# The critic

After an hour with a picture you stop seeing it. Somebody who has not watched it being made finds the missing paw in a minute. Do this before the user sees the result, so that they do not have to look at drafts.

**Once per video, not after every change.** A critic opens many pictures and costs a lot. If the user said no critic, or asked to save usage, go through the same list yourself.

## 1. Measure the sound

First, and not by the critic: it cannot hear either. This works with any finished video:

```bash
cargo run --release -- critic out/video.mp4 out/critic
```

| `report.txt` says | It has to be | If not |
|---|---|---|
| loudness | about -14 LUFS, between -16 and -12 | The engine does this by itself. For the user's own track: `ffmpeg -i in.mp4 -c:v copy -af loudnorm=I=-14:TP=-1.5:LRA=11 out.mp4` |
| highest peak | not above -1 dBFS | the same |
| `silent` | not there, unless the film holds its breath | The loudness is a mean and hides this: one sound far too loud pushes the music down to nothing. Listen to the parts with `s.level()`. `check` and `render` say it too |
| `hit` | a blow, a landing or a cut and its sound at most 60 ms apart | take both times from one constant. Notes of the music that happen to fall nearby do not count |

Fix the sound before you ask the critic. A film without sound needs a reason.

## 2. Cut the film up

The same command has filled the folder:

| File | For |
|---|---|
| `story-1.png`, ... | a picture every 0.35 s, in order: the story, and dead time |
| `first-second.png` | what a thumb sees before it scrolls on |
| `phone.png` | eight moments as small as on a phone, and again without colour |
| `quiet.png` | places where nearly nothing changes for 0.7 s or more: beginning, middle, end of each |
| `flicker.png` | single frames unlike the ones before and after: a blink, a flash, or a hero who is at the other end of the picture for one frame |
| `jumps.png` | frame by frame through cuts and blows |
| `loop.png` | the last three pictures, then the first three |
| `still-*.png` | full size, for drawing, faces and joins |

Run `cargo run --release -- check` before you ask, and fix what it names: the critic is for what cannot be measured.

Add strips of consecutive frames around every change of pose, because faults in motion live between the key poses: `cargo run --release -- sheet out/critic/strip-3.3.png 12 3.3 4.3`.

For a film that explains something, add the `facts.md` from step 4: every claim in the words of the film, a link to the source, the sentence in the source that says so, read on the page itself and not in a search result. A claim without a source leaves the film.

## 3. Ask

Start one fresh subagent. It gets the folder, `marks.md`, what the user asked for in the user's words, and where the film will be shown. **Do not explain the story or the joke, do not name faults you already know**, and do not say what you are proud of: whether a stranger understands it is the first thing you want to find out. Without subagents, open the pictures yourself in this order and write the list down before you fix anything.

> You are a demanding art director. You did not make this film. Do not be polite and do not invent faults. Look only, change nothing.
>
> **First open only the `story` pictures in FOLDER and write down, before anything else: what happens, and why it is funny, or what one is supposed to learn or feel.** If you have to guess, say where.
>
> Then read `report.txt` and open every other picture; cut closer crops of faces, hands and joins if you need them. The user asked for: "...". It will be shown: WHERE, loops or not.
>
> 1. **Joke.** Is there a set-up, a pause and a payoff? Name the second of each. Does somebody who sees it for the first time get it without an explanation? Does the reaction follow the payoff at once?
> 2. **First second.** Is there something to look at immediately: somebody, something moving, a question?
> 3. **Dead time.** Go through every `quiet` place in the report, and through neighbours in `story` that look the same. For each, one verdict: a pause that makes the viewer wait for the payoff, or dead time. A big thing that has arrived and then just stands there for longer than 0.7 s is dead time, even if dust still moves around it.
> 4. **Phone.** In `phone.png`: can hero, face and words be read at this size? Look at the grey copies: does the hero stand out from what is behind, or does something of the same brightness stick out behind head and shoulders?
> 5. **Facts**, if the film explains something: open every source in `facts.md` and compare. Wrong, exaggerated or without a source is a must-fix.
> 6. **Loop**, if it loops: in `loop.png`, does anything jump between the last picture and the first?
> 7. **Marks.** MARKS is the list by which one should know the heroes and the style. Without looking at it first say how the heroes look and which style this is; then open it and count: seen at once, hard to see, missing. Fewer than nine of ten seen is a must-fix.
> 8. **Drawing.** Follow every arm, leg, wing and neck from the body to its end: does it grow out of the body or lie on it like a sausage, can one see its way, does the hand close round what it holds? Then anatomy, things detached, see-through or cut through each other, faces that collapse between poses.
> 9. **Motion.** Clear poses, nothing pops, slides or vanishes, also at cuts. Judge every row of `flicker.png`: wanted, or a mistake?
> 10. **Light and space.** Composition, one thing to look at. Do room and things have as much volume as the heroes, are all seen by one camera, does one know every thing at first sight?
> 11. **Logic.** How things are held, where they come from and go to, where shadow, rain and reflection fall.
> 12. Where does it still look made by a computer?
>
> Answer: your retelling from the beginning; one line per point 1 to 7 (good, does not apply, or what is wrong); then at most 12 faults, worst first: second, place, what is wrong, a concrete fix. One line on what must not be touched. Verdict: show it, or fix first, and which numbers.

## 4. Fix

If the retelling is not your story, the film is not finished, however well it is drawn: change the staging, not the explanation.

Take the must-fixes and the cheap ones. The critic can be wrong: look at the frame it names before you change it. Afterwards render, run the `critic` command again and check the same places yourself. Tell the user what is still weak, instead of hiding it.
