# Styles

A style is first of all **how things are built**: how large a head is, what an eye is made of, whether an elbow exists, where the ground lies, whether anybody ever stands still. A **look** is only the last part of it: how the finished shapes are lit, outlined and printed. The same cat in twelve looks is twelve times the same cat.

`dedraw style "THE REQUEST"` prints a card for the style that the request names, or three that suit its subject; `style list` names them all. A card is a direction. Fill it with this story and change what does not fit.

**The test:** take away all colour and shading. Do the bare outlines of heroes and place still tell which style it is? If they would fit into any other film, draw the bodies again. The ready people of `people.md` have the proportions of the house style: other `head`, `tall`, `trunk`, `gaze`, `eyes`, `jaw` bring them a part of the way, and for everything further you paint the body yourself (`bodies.md`), humans as well.

## Which one

- **The user names a style** ("like clay", "8-bit", "noir"): take the nearest look and change it until it is what they said.
- **The user shows a reference**: look at it, answer the seven questions below from what you see, build that.
- **The user names an artist, studio or channel**: take the traits (line, palette, rhythm), not their characters, logos or scenes, and say so in one sentence.
- **"In your style", "like the examples"**: `painted`, ink, brush and lamps.
- **Nothing about style**: choose from the subject, with the three cards of `style`. A lullaby is not a comic, a bank is not clay.

The looks, to be used as they are or as a beginning:

| Look | What it is | Suits | Draw it so |
|---|---|---|---|
| `painted` | brush, ink line, lamps | stories, night, cosy places | strong lamps, rich sets, material on everything |
| `cartoon` | clean two-tone, bold line | comedy, characters | clear silhouettes, big heads, snappy poses |
| `flat` | one colour and a shadow, no line | products, explainers | big simple forms that differ in brightness, or they melt together |
| `papercut` | sheets with shadows | children, holidays, explainers | few large parts in layers, no gradients; heroes with `Gaze::Dots`, `lashes: 0.0`, `mitts: true` |
| `clay` | plasticine under a lamp | humour, food, children | fat round forms, high `.round()`, no thin parts |
| `watercolor` | transparent paint, paper edge | nature, memories, calm | daylight, light colours, much empty space |
| `comic` | thick ink, dots in the shadow | action, adverts | diagonals, close-ups, lettering |
| `engraving` | one ink, tone made of lines | history, mystery, irony | light from one side, `.round()` on everything: lines follow the form |
| `print` | five flat inks with grain | posters, music, culture | strong contrast, few objects, large type |
| `chalk` | powder on a dark board | teaching, ideas | simple signs, light colours on empty board |
| `neon` | dark bodies, shining lines | music, technology, city | few objects, black space, `.glow()` on the main one |
| `pixel` | large pixels | games, retro | thick simple forms, nothing thinner than 16 px |

`painted`, `cartoon` and `comic` separate things by their outline. `flat`, `papercut`, `clay` have none: neighbours must differ in brightness. Check faces at full size in `pixel`, `print` and `chalk`.

## Your own

Every field of `Look` can be changed:

```rust
let noir = Look { line: 0.6, vivid: 0.0, glow: 1.3, soft: 1.4, ..look("painted") };
let two = Look { colors: &["#f6efe0", "#e4572e", "#1f2a44"], line: 0.0, ..look("print") };
let gameboy = Look { colors: &["#0f380f", "#306230", "#8bac0f", "#9bbc0f"], size: 8.0, ..look("pixel") };
Film { look: noir, .. }
```

| Field | |
|---|---|
| `shade` | `Paint`, `Cel`, `Flat`, `Clay`, `Paper`, `Wash`, `Neon`: how light becomes colour |
| `print` | `None`, `Hatch`, `Dots`, `Pixels`, `Chalk`, `Wash`, `Inks`: what happens to the finished picture |
| `line`, `own`, `ink` | width of outlines (0 none), how much they take the colour of the thing, their colour |
| `ground` | paper, board or night under everything |
| `glow`, `soft` | strength of light in the air and of soft shadows |
| `vivid`, `lift` | colourfulness (0 is grey), brightness |
| `size`, `colors` | pitch of lines, dots or pixels; the only inks allowed |

Seven questions for a style you have to build: **line** (none, thin, bold; which colour), **light** (from where, how many tones), **palette** (which three to five colours), **shapes** (round, angular, long), **surface** (smooth, grainy, brushed), **movement** (smooth or in steps, fast or slow), **sound**. Only the first five are the look. The rest is how you draw and time it.

## A look that changes on the way

One film may go through several looks, on a word, a beat or a step through a door. Each one **comes in its own way**, or the change looks like a filter: paper is torn, chalk is rubbed on in strokes, neon flashes up from the middle, pixels fall into place as blocks, paint comes with a broad brush. 0.25 s is enough. `arrive` in `examples/talk.rs` has these five. Change the set too, not only the surface: in paper the wall is layers of torn card, and nothing is out of focus in paper and pixels.
