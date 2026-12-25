# Drawing well

## The picture first

- **One thing to look at.** It fills a third of the frame or more, sits off centre, has empty space on the side it faces, and is the place with the strongest contrast.
- **Depth.** Something near, the stage, something far. Far things are paler, smaller, less detailed.
- **A few colours.** One ground, two or three paints, one accent that appears only where the eye should go. Shadows are violet or blue, not grey.
- **Check it small.** If the thumbnail does not read, lower the contrast of the set, not of the character. Nothing of the same brightness may stick out behind a head: move the mountain, not the hero.
- **The first frame is a thumbnail.** Somebody or something is already moving in it.

## Light

Choose one main lamp and put it in a place that exists in the scene: a lantern, a window, the sun. Add a weak second one of the opposite temperature (warm lamp, blue night) and a low `ambient`. Height decides the drama: 100-250 over the picture gives strong form, 700 and more gives calm daylight. A lamp with a negative height stands behind and lights only edges.

Everything that stands throws a shadow: `soft` with a flat oval under it, before the thing itself. Without it things float.

## One space for heroes and things

The people of the engine have volume and turn in space. Put them beside a table, a clock and a screen that are drawn straight from the front, and they sit among cardboard. That is the first thing a viewer dislikes, and one screen in a perspective of its own is worse than all of them flat. So before you draw anything decide on **one eye for the whole frame**:

- **Everything that stands in the room is a `Solid`** put there with `a.stand_in(&it, &eye, place, size, heading)`: table, screen, clock, cans, shelf, window frame, chair, box, car. The hero takes his place and size from the same `eye.see`, his turn from `eye.yaw`. `world.md` has a whole room made this way.
- **The eye is a little above and a little aside**: one sees the top of a table and its front edge, the upper side and one side of a clock. An eye exactly in front, at the height of the table, makes everything flat again.
- **Show a thing from the side by which one knows it.** A screen from behind needs its foot, the round of its back, a cable and the light it throws on the face; from three quarters nobody asks what it is. If the thumbnail does not tell, turn it.
- **What is painted by hand gets the same**: thickness at an edge, a side in shade, a shadow on what it stands on, lines that run where the others run.
- **Let the eye move a little**, a few degrees in a shot. Volume is seen in motion.
- Flat is right where everybody is flat: the looks `flat` and `papercut`, a chart, a letter, a poster on the wall.

## Things

Draw forms as `blob` through 6-12 points, not as circles and rectangles. Order: cast shadow, body with `obj`, details inside `clip`, small lines with `pen`, light with `brush`. Give each object one detail that tells its story: a chipped edge, a patch, steam. Three of these do more than a thousand dots.

## Characters

Design one for this film: who is it, what do they want, which basic shape (pear, brick, noodle), what makes the black silhouette recognisable.

**Humans come from the engine**, and so do animals that are humans in a mask, see `people.md`. **Whoever has a shape of its own you draw**, on the bones of the engine so that it moves and speaks: `bodies.md`. For all you draw:

- Heads large, features low and close together: friendly. Eyes with a highlight, both looking at the same point.
- Paws are mittens with a thumb, or four short fingers. Draw them large, holding something. The thing goes between the fingers and the thumb. If a creature needs a real hand, take one of the engine's: `b.hand` in `bodies.md`, or `CUP.draw(a, &skin, 3.0, false)` inside `a.with(Aff::at(wrist, angle, size, size), ...)`.
- An arm grows out of a shoulder, not out of the cheek and not from under a beard; it is thicker there. A limb that lies on its body is painted with `a.grow`, one behind it before the body. A tube with a round end on top of a coat is the fault that critics name most often: on a trunk of your own take the ready arm: `b.sleeve`, or `who.arm_on` for a figure painted without bones, both in `bodies.md`. Sleeves are wider than arms and have folds at the elbow.
- In a close-up it is the same hand as in the wide shot: colour, cuff, thickness, and the side it comes from.

**Each pose is a new drawing.** On bones the outline follows from them in every frame. Without them write all lines of the body again: when the weight moves, the back bends, the shoulder rises, the head tilts. Then use the same line numbers so that `Reel` can go from one to the other (`ramen.rs` is the model).

| Feeling | Draw |
|---|---|
| joy | cheeks push the lower lid up, mouth open and wide, body stretched |
| surprise | eyes round, brows high, small open mouth, body leans back |
| thinking | eyes up and to the side, mouth to one side, head tilted |
| tired | upper lid half down, shoulders low, everything a little late |

## Time

The film has sixty pictures a second, and every one is different. What makes it alive is not their number but that nothing starts, moves and stops together.

- **Pose, hold, pose.** A hold lasts 0.4-1 s so that it can be read; the change between two takes 0.15-0.35 s.
- **Before a move, a small one the other way.** After it, a little too far and back.
- **Order:** eyes, head, body, then loose things (tail, scarf, ears, hair) with a delay: `reel.loose`, `reel.tail`, `spring`.
- **A blow** has five parts: wind-up, the fast move (0.05-0.1 s), one or two pictures of contact with everything squashed, the shake (camera a few pixels, 0.2 s), what is left lying. A white flash instead of the contact hides the best picture.
- **First the cause, then what it does.** The blow lands, two or three pictures later the hat flies, and the face after that, not before and not a second late. Who is pushed leans while the other still lies against him.
- **Nothing on faces.** Snow, rain, feathers, dust, steam and falling leaves pass beside eyes and mouth: there they look like dirt. Ready dust, smoke and sparks are in `effects`, see `api.md`.
- **A colour stays.** Skin, clothes, curtains have one colour through the whole film. Light may change, then it changes on everything.
- **Everything has a way in and out.** Things come from somewhere and leave to somewhere. What appears or vanishes in place needs a reason one can see.
- **Never dead.** In a hold something small lives: breath, blink, steam, rain, leaves. `check` finds the places where nothing does.
- **Speeds differ.** If everything moves for the same 0.3 s with the same curve, it looks like a slide show.
- Start within half a second. The last picture stays 1.5 s, or matches the first if it is a loop.

**The camera** moves for a reason: it follows somebody, comes closer when it matters, shakes when something lands. Slow and soft: 5 to 12 % in a shot of 3 s. Cut wide, close, wide. Cut on a movement, and let the movement go on in the next shot from the same place and in the same direction. Keep the direction in which people look. A film of 10 s with one still camera is a poster that moves: give it at least one closer shot, for the face that reacts.

## A joke, a story

Somebody wants something, something is in the way, it goes differently than one thinks. Set-up, a pause of 0.5-1 s in which the viewer already guesses, payoff, and at once a reaction: a face, large enough to read. The reaction is the joke. If the last face is smaller than a quarter of the picture, go closer.

## Explaining something

One idea per shot, one short sentence per idea. Show what the words cannot: go inside, change the scale, turn an invisible thing into a character. Get the facts right before drawing; a simplification is fine, a false cause is not. The film must be understood without sound.

**A danger, for children:** never a child who gets hurt and is fine a second later, and no friendly face on the dangerous thing. Let an object make the mistake, show the reason and what to do instead, and tell the user that a grown-up has to say it in words too.

## The user's own character

Open their picture and write down five or six things that make it that character and nobody else. Put a ruler over it and read the points of every line off it:

```bash
ffmpeg -nostdin -y -i hero.png -vf "scale=1000:-1,drawgrid=w=100:h=100:t=1:c=red@0.6" -frames:v 1 ruler.png
```

Draw it with `blob` and `line` in the same coordinates, lay your frame beside the original, correct, and only then draw other poses. Crop the head at double size and do it again: likeness sits in the eyes. Their picture stays in their project.

## When something is wrong

| You see | Usually |
|---|---|
| A shape crosses itself, a dark hole | Points not in order around the edge |
| Looks like stickers on a board | No shadow under things, lamp too high, `.round()` too small |
| Everything is equally loud | Too many saturated colours, too much detail outside the centre of interest |
| Too dark or burnt out | `power` and `reach` of the lamp; a thing right under a lamp needs a higher lamp |
| A pose melts on the way | Two drawings too far apart: put one between them, or cut |
| Moves like a robot | Everything arrives together: `reel.loose`, eyes first, tail last |
| Flicker | `seed` or a point depends on the number of things: tie it to the thing itself, `a.steady` |
| Something jumps for one frame | A condition switches from one formula to another: both must give the same value at that moment |
