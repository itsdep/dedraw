//! Cards of styles: how bodies, faces, places and movement are built in each of them. A `Look` only prints what is already drawn; the card says what to draw.
//! Whoever draws takes the first style that comes to mind, always the same one, so the cards come by the words of the request, and the rest from dice.
use crate::geom::hash;

struct Card {
    name: &'static str,
    /// Words by which somebody asks for it.
    named: &'static str,
    /// Subjects and moods it suits.
    suits: &'static str,
    bodies: &'static str,
    faces: &'static str,
    line: &'static str,
    colour: &'static str,
    place: &'static str,
    letters: &'static str,
    moves: &'static str,
    sound: &'static str,
    code: &'static str,
}

const CARDS: [Card; 21] = [
    Card {
        name: "RUBBER HOSE, the first sound cartoons of about 1930",
        named: "rubber hose|1930|1920|30s|old cartoon|vintage cartoon|black and white cartoon|swing",
        suits: "music|dance|band|jazz|kitchen|farm|ship|sailor|devil|skeleton|train|machine|baker|bar",
        bodies: "A bean or a pear for the trunk, a ball for the head. Arms and legs are hoses of one thickness, never an elbow or a knee: they bend in one curve and stretch when they reach. White gloves with three fat fingers and three dashes, shoes like loaves",
        faces: "Two tall black ovals that touch, a wedge of white cut out of each; no iris. Brows float above the head. The mouth is a wide black shape under a cheek line, one tooth",
        line: "One black pen line of the same thickness everywhere, thick, closed",
        colour: "Black, white and four greys, faintly brown. Black trunks and limbs, white face and gloves",
        place: "A soft grey wash without outlines, everything a little bent. Any thing may have a face and bounce along: the barrel, the moon, the pot",
        letters: "A round title card by hand, white on black, in an oval frame",
        moves: "Nothing ever stands: everybody bobs down and up on every beat, also in the background. Steps of 24 a second. Things turn into other things. Side view, long shots, a round iris opens and closes",
        sound: "Saloon, a clarinet, a wood block on every step",
        code: "Look { shade: Shade::Cel, vivid: 0.0, line: 1.5, glow: 0.2, soft: 0.2, ..look(\"cartoon\") }, on(t, 24.0). Bodies by hand (bodies.md): tube(&rope(..)) for limbs. A little grain, a scratch now and then, the light flickers by 2 %",
    },
    Card {
        name: "GRIM DARK FANTASY",
        named: "grim|dark fantasy|gothic|horror|scary|brutal|sinister",
        suits: "knight|sword|war|monster|demon|dragon|witch|dungeon|curse|grave|king|undead|wolf|battle|death",
        bodies: "True proportions, hard and heavy: the head an eighth of the height, shoulders broad, neck short, back bent by the weight of what is worn. Layers over layers: cloak, mail, fur, straps, bones, all of it torn and too large. Gnarled large hands. Outline with spikes and rags, no round corner",
        faces: "Eyes are small and lie deep in shadow, only a glint in them. Cheekbones, broken nose, scars, a mouth like a cut. No smile, no cheeks",
        line: "Thin and broken, gone in the shadow; form comes from light alone",
        colour: "Wet black, iron, moss, bone. One ember or poison colour on less than a twentieth of the picture",
        place: "Too large for people: a gate, ruins, dead trees that go out of the frame. Fog in layers, a low horizon, ravens, rain or ash in the air",
        letters: "Few, small, wide apart, like cut in stone",
        moves: "Slow and heavy, long holds in which only cloak, rain and embers move, then one blow. From below, very far or very near",
        sound: "Tension or Epic, a low drum, wind, iron",
        code: "Look { line: 0.45, vivid: 0.45, glow: 1.5, soft: 1.5, ..look(\"painted\") }, ambient 0.12, one lamp behind the hero (negative height) and one weak cold one. Two thirds of the frame stay dark. People: head: 0.68, tall: 1.12, build: 1.4, eyes: 0.6, gaze: Gaze::Slim, lashes: 0.0, brows: 1.6, own cloak and armour over them, better all by hand",
    },
    Card {
        name: "PICTURE BOOK FOR THE SMALLEST",
        named: "toddler|baby|babies|picture book|bedtime|cute|kindergarten|nursery|for small children|preschool",
        suits: "sleep|moon|sheep|duck|bear|bunny|bath|teddy|goodnight|friends|ball",
        bodies: "Every hero is one shape: an egg, a ball, a bean. The head is half of it or there is no neck at all. Arms and legs are short stubs, hands without fingers. Sizes as a child feels them: the fish as large as the boat",
        faces: "Two dots far apart and low, a tiny nose between them, a short bow for a mouth. Nothing else",
        line: "None. Edges like cut or dabbed with a sponge",
        colour: "Five chalky light colours on cream; the hero is the only warm one",
        place: "Three things at most, each one simple shape, and much empty paper. No perspective: ground is a band, the sea is a row of bows",
        letters: "One large round word at a time, it may take part in the game",
        moves: "Slow, one thing after another. The same happens three times, the third time differently. Soft squash, no cuts in the middle: the page turns",
        sound: "MusicBox or Pizz, slow, each hero one note",
        code: "look(\"flat\") with grain, or \"papercut\"; bodies by hand (bodies.md) as single blobs, or head: 1.6, tall: 0.35, trunk: 0.65, gaze: Gaze::Dots, lashes: 0.0, mitts: true",
    },
    Card {
        name: "FILM NOIR",
        named: "noir|detective|hardboiled|black and white film|1940",
        suits: "crime|murder|night|rain|city|private eye|secret|betrayal|smoke|bar|office|spy|thief",
        bodies: "Wedges: broad shoulders, a coat to the calves, a hat that hides half of the face. Long thin hands with a cigarette, a glass, a letter. People are first of all shadows on a wall, larger than themselves",
        faces: "Half of it is black. One eye in a strip of light, straight nose, lips as one dark shape",
        line: "None in the light; black shapes meet white ones",
        colour: "Black, white, three greys. One thing may be red, once",
        place: "Blinds that lay stripes over everybody, wet streets with lamps in them, a fan, stairs from above",
        letters: "A typewriter, or neon with one dead letter",
        moves: "Still people, moving smoke and shadows. The camera hangs tilted, looks from the floor or the ceiling, cuts from a face to a hand",
        sound: "Tension, a lonely Clarinet or Brass, rain, steps",
        code: "Look { line: 0.3, vivid: 0.0, glow: 1.4, soft: 1.3, ..look(\"painted\") }, ambient 0.06, one hard lamp from the side, shadows as shapes of your own; or \"engraving\"",
    },
    Card {
        name: "MODERN CARTOON OF THE FIFTIES",
        named: "mid-century|midcentury|1950|1960|50s|60s|retro advert|atomic age|modernist",
        suits: "office|city|coffee|advert|product|boss|traffic|television|holiday|cat|cocktail|science|explain",
        bodies: "Triangles, rectangles and wires: a trunk like a trapeze, legs like two pins, a head like a leaf. Everybody another shape. Nothing round where an angle will do",
        faces: "Both eyes on the same side, or one large and one small; nose first of all. A dash for the mouth",
        line: "Thin, dry, broken, and it misses the colour: the patch lies a finger beside its line on purpose",
        colour: "Mustard, turquoise, coral, olive on a pale ground, with textures of sponge and dry brush in single patches",
        place: "Not a room but signs for it: a window hangs on nothing, one patch of colour is the floor",
        letters: "Thin capitals that hop, mixed sizes",
        moves: "From pose to pose in a snap, then quite still. on(t, 12.0). One limb moves, the rest waits. Places change by sliding patches",
        sound: "Stroll, bongos, Pizz, Flute",
        code: "Look { line: 0.0, ..look(\"flat\") } and thin a.pen lines laid beside the shapes; shapes with cut(), bodies by hand (bodies.md)",
    },
    Card {
        name: "JAPANESE WOODBLOCK PRINT",
        named: "ukiyo|woodblock|japanese print|edo|hokusai",
        suits: "sea|wave|mountain|samurai|snow|bridge|fish|boat|geisha|cat|rain|ghost|autumn",
        bodies: "Small people bent by wind or work, robes as large folded shapes that hide the body; hands and feet tiny. Nature is larger than all of them",
        faces: "A long oval, a nose in one stroke, two slits, brows high on the forehead",
        line: "Dark blue, swells and thins like a brush, ends in hooks",
        colour: "Prussian blue, straw, brick, grey green, flat without light. One gradient at the edge of the sky, wood grain through all of it",
        place: "Seen from high up, no vanishing point; bands of mist, one huge thing cut by the edge in front",
        letters: "Upright in a slip at the edge, a red seal",
        moves: "Almost still: the wave rolls, snow falls, sheets slide over each other like paper. The camera only wanders along the sheet",
        sound: "Calm, Pizz as a koto, Flute, a wood block, long silence",
        code: "Look { shade: Shade::Flat, line: 1.0, ink: hex(\"#1c2c58\"), glow: 0.0, soft: 0.0, ..look(\"print\") }, a gradient with a.fill, grain by pen lines of 2 to 4 %",
    },
    Card {
        name: "PAGE OF A MEDIEVAL BOOK",
        named: "medieval|manuscript|middle ages|illuminated|tapestry|bayeux",
        suits: "king|queen|monk|castle|dragon|knight|legend|feast|saint|snail|hunt|plague|bread|history",
        bodies: "Nobody has weight: they stand on tiptoe beside each other, hips to the side, heads tilted. Important ones are twice as large. Hands are huge and talk. Animals drawn by somebody who only heard of them",
        faces: "All in three quarters, heavy lids, a long nose from the brow, a small sour mouth, pink spots",
        line: "Thin brown pen, careful, a little shaky",
        colour: "Lapis, vermilion, green, leaf of gold that flashes when the camera moves; parchment with stains",
        place: "No depth: the castle is as high as a man, the ground a row of hills like loaves. A border of tendrils in which snails and rabbits go about their own affairs",
        letters: "A large painted first letter, black letter on a scroll that comes out of the mouth",
        moves: "Like cut-out figures pushed over the page, on(t, 12.0), a mouth that only opens and shuts. The page turns, the border comments",
        sound: "Flute, Pizz, a hand drum",
        code: "Look { line: 0.6, ink: hex(\"#4a2c1c\"), glow: 0.0, soft: 0.1, ..look(\"flat\") }, ground #ecdcb4; bodies by hand (bodies.md)",
    },
    Card {
        name: "LINOCUT",
        named: "linocut|lino|woodcut|expressionis|block print",
        suits: "fisherman|harbour|storm|sea|miner|work|factory|tree|wolf|winter|crow|bread|hands|poor|protest",
        bodies: "Hewn: heavy arms, broad backs, hands as large as faces, everything out of straight cuts with sharp corners",
        faces: "A mask of a few white cuts in black: brow, nose, cheek, furrows. Eyes are holes with one white chip",
        line: "White lines cut out of black, wedge shaped, side by side along the form. No outline",
        colour: "Black and paper, one more block in rust or sea green that does not quite meet the others",
        place: "Fills the sheet to the edge with cuts: rays in the sky, waves like knives, no empty air",
        letters: "Cut as well, crooked capitals, black in white",
        moves: "Jumps like a new print each time, on(t, 8.0) for people, the cuts shimmer. Hard cuts, large faces",
        sound: "Beat or Tension, knocks of a press",
        code: "Look { shade: Shade::Flat, colors: &[\"#efe6d2\", \"#17130f\", \"#b4502c\"], line: 0.0, ..look(\"print\") }, shapes with cut(), wedges with tube(&l, |u| ..) from thick to nothing",
    },
    Card {
        name: "SHADOW THEATRE",
        named: "silhouette|shadow theatre|shadow puppet|paper silhouette",
        suits: "fairy tale|legend|prince|princess|bird|forest|night|magic|love|desert|journey|moon",
        bodies: "Black profiles, never from the front. Everything is told by the edge: nose, fingers, lace, feathers, each finger free. Slim, long necks, joints one can guess",
        faces: "Only the profile and one cut-out eye",
        line: "None, but fine cuts through which light falls",
        colour: "Black before one glowing colour that changes with the hour: amber, rose, green, deep blue",
        place: "Layers of thin paper, paler with distance; leaves and ornaments frame the picture like a window",
        letters: "Cut out of black, light behind them",
        moves: "Gliding, from the joints, noble. Nobody turns: he flips. Slow camera to the side, near layers pass fast",
        sound: "Dream or Calm, Flute, MusicBox",
        code: "Everything in one black Mat, a.fill gradient and a.glow behind it, a.defocus for near leaves; look(\"flat\") with line: 0.0. Bodies by hand (bodies.md) with b.turn at PI/2",
    },
    Card {
        name: "DRAWN BY A CHILD",
        named: "child's drawing|children's drawing|drawn by a child|felt pen|felt-pen|crayon|kid drew|naive",
        suits: "family|my dad|my mum|house|dog|school|holiday|sun|letter to|birthday|pet",
        bodies: "A potato with a head on it, arms from where the ears are, fingers like the rays of a sun, as many as there was room for. Dad reaches the clouds, the dog has five legs",
        faces: "Dots in circles, a mouth from ear to ear, hair in single strokes, lashes on everybody",
        line: "Wobbly, goes over the end, traced twice where it mattered",
        colour: "Six felt pens straight from the box, filled with strokes that miss the edge and leave white",
        place: "A strip of green below, a strip of blue above, nothing between. The sun sits in the corner. Things stand on their own ground lines",
        letters: "Capitals of every size, one the wrong way round, an arrow to who is who",
        moves: "The line trembles: three drawings of the same, on(t, 8.0). Things hop along like held in a hand",
        sound: "MusicBox, a bit wrong, mouth noises, Pizz",
        code: "look(\"chalk\") is not it: white paper, a.pen lines in the colour itself, filling by many pen strokes in a.clip; seed from (t * 8.0) as i32",
    },
    Card {
        name: "INK AND WATER, a few strokes on empty paper",
        named: "ink wash|sumi|zen|brush painting|calligraphy|minimalist",
        suits: "mountain|crane|heron|bamboo|monk|silence|poem|river|carp|horse|tea|spring|old man|memory",
        bodies: "Each part one stroke that begins wet and ends dry: the back, the sleeve, the leg. Leave out what the eye adds by itself",
        faces: "Three or four touches; from behind or far away none",
        line: "The brush is everything: thick, thin, split at the end",
        colour: "Black in five waters, paper, one red spot",
        place: "Two thirds empty. A mountain is one pale wash whose foot is lost in mist",
        letters: "One column by brush, a red seal",
        moves: "Strokes appear in the order in which a hand draws them, water spreads. Then one small movement: a fish, a leaf. No cuts",
        sound: "Calm, one Flute, wind, a drop",
        code: "Look { vivid: 0.0, line: 0.0, ..look(\"watercolor\") }, tube(&l, |u| ..) with changing width, a.brush and a.soft for the wash; let strokes grow with l.part(0.0, k)",
    },
    Card {
        name: "SATURDAY ACTION ANIME",
        named: "anime|manga|shonen|mecha",
        suits: "duel|fight|robot|school|power|speed|football|race|sword|hero|rival|sport|noodle",
        bodies: "Long legs, narrow hips, small hands and feet, hair as a few large spikes with a will of its own. Coats and belts that fly. Poses on a diagonal, one hand towards us, huge",
        faces: "A pointed chin, nose a dot, large eyes high as a third of the face with two lights in them; mouth tiny, or in a shout as large as the head",
        line: "Thin, sharp, thicker only on the outside",
        colour: "Skin in two tones with a hard edge, skies like glass, one complementary colour for each hero",
        place: "Painted finer than the people: clouds as towers, wires, a railing. In action it is gone: only lines that run to the middle",
        letters: "Large, slanted, slammed on",
        moves: "Holds of a second in which only hair, cloth and the background move; then three frames of blow, a white one, a black one. Close-up of eyes in a strip. The camera flies along diagonals",
        sound: "Epic or Chase, a stop before the blow",
        code: "Look { line: 0.7, vivid: 1.25, ..look(\"cartoon\") }; people: head: 0.95, tall: 1.2, jaw: -1.0, eyes: 1.3, nose: 0.4, hair painted by hand; a.speed for the lines",
    },
    Card {
        name: "FLAT SITCOM",
        named: "sitcom|adult cartoon|tv cartoon|web cartoon|flash cartoon",
        suits: "family|sofa|office|neighbour|beer|boss|meeting|couple|argue|phone|politics|gaming|roommate",
        bodies: "Simple and unflattering: a belly over the belt, no neck, thin arms, legs like posts. Everybody the same height of eyes, clothes never change",
        faces: "Two white balls that touch, a dot in each, half a lid in the colour of the skin. A chin that goes under the lip or none at all, stubble as a patch",
        line: "Thin, even, black",
        colour: "Flat supermarket colours, no light, a single darker tone under the chin",
        place: "The same room straight from the side, like a stage: sofa, lamp, picture. A few props that matter to the joke",
        letters: "None, or a sign in the background that is the second joke",
        moves: "Almost none: mouths, lids, one arm. Dead pan, pauses too long, then something quick and awful without a change of face. on(t, 24.0)",
        sound: "Lofi or a cheap Honky for two seconds, then only room and voices",
        code: "Look { line: 0.7, glow: 0.0, soft: 0.1, ..look(\"cartoon\") }, shade: Shade::Flat; faces by hand (white balls), bodies by hand or trunk: 1.1, tall: 0.5, build: 1.5, head: 1.1",
    },
    Card {
        name: "POSTER OF THE TWENTIES, circles and wedges",
        named: "art deco|bauhaus|constructiv|geometric|1920s poster|suprematis|avant-garde",
        suits: "train|ship|factory|sport|speed|machine|city|engine|music|race|electric|theatre|travel",
        bodies: "Built with compass and ruler: head a circle, shoulders a trapeze, arms bars. A crowd is one body repeated",
        faces: "A profile as a straight edge, or an empty circle with one shadow across it",
        line: "None; edges as with a knife, a spray of grain along one side of each shape gives it volume",
        colour: "Red, black, cream, one steel blue",
        place: "Diagonals from corner to corner, giant wheels and bows seen from below, beams of light as wedges",
        letters: "Part of the building: huge blocks along the diagonal",
        moves: "Like machines: pistons, turning wheels, pieces that slide in and lock on the beat. No soft curve",
        sound: "Chase or Beat, knocks of metal in time",
        code: "Look { line: 0.0, colors: &[\"#efe4cc\", \"#d23a24\", \"#17191c\", \"#3c6078\"], ..look(\"print\") }, board, cut(.., 0.0, ..), arc",
    },
    Card {
        name: "CUTAWAY, the thing with its lid off",
        named: "blueprint|cutaway|technical drawing|infographic|schematic|diagram",
        suits: "how|works|engine|machine|body|heart|building|submarine|computer|why|science|explain|rocket",
        bodies: "Tiny workers of three shapes in helmets who live in the thing and do its job; the thing itself is exact and huge",
        faces: "Dots, seen from afar; what they feel is in the back and the arms",
        line: "Thin technical lines of two weights, dashed where hidden, small numbers with leaders",
        colour: "Blue paper with white lines, or paper with three flat inks; what matters now is the only warm one",
        place: "One big section through the middle, seen at a slant from above, every room with its own small story",
        letters: "Small capitals on leaders, large numbers",
        moves: "One camera that travels through the section without a cut; what flows flows all the time, the warm spot leads",
        sound: "Stroll or Lofi, clicks, valves",
        code: "Look { line: 0.4, glow: 0.1, soft: 0.2, ..look(\"flat\") }, a.camera from place to place; iso view by hand",
    },
    Card {
        name: "PUPPETS UNDER A LAMP, wool, felt and plasticine",
        named: "stop motion|stop-motion|puppet|felt|plasticine|claymation|wool|knitted",
        suits: "food|kitchen|winter|christmas|mouse|garden|grandma|baker|sheep|cosy|snail|vegetable|toy",
        bodies: "Heavy below, small above, so that they stand by themselves. Fat fingers, thumb prints, seams, buttons, wool. Clothes too thick for their size",
        faces: "Beads or buttons pressed in, brows as rolls laid on, a mouth that is exchanged from picture to picture",
        line: "None; a dark gap where two pieces meet",
        colour: "Warm and dusty, like dyed wool, one lamp and its dark corner",
        place: "A table top: trees of moss, a sea of foil, a moon on a wire one can see. Very shallow focus",
        letters: "Matches, buttons, bread dough",
        moves: "on(t, 12.0) for everything, a small tremble in what stands still, weight in every step",
        sound: "Pizz, Clarinet, small wooden noises near the ear",
        code: "look(\"clay\"), high .round(), .rough(0.5) for wool and short pen strokes along the edge, a.defocus before and behind; mitts: true, gaze: Gaze::Dots",
    },
    Card {
        name: "GAME OF THE NINETIES",
        named: "pixel|8-bit|8 bit|16-bit|video game|arcade|retro game|console",
        suits: "game|jump|coin|level|dungeon|robot|race|boss|hacker|computer|plumber|space",
        bodies: "Three heads high, hands and shoes too large, no detail below four pixels; known by the hat and one colour",
        faces: "Two upright pixels, no mouth",
        line: "One dark pixel round the hero, none round the place",
        colour: "Sixteen colours; sky in bands, shade by a chequer pattern",
        place: "Seen from the side in tiles: blocks, pipes, ladders, three layers that pass at three speeds. Bar and score at the top, and the story may happen in them",
        letters: "A pixel font in a frame, letter by letter with a tick",
        moves: "Three pictures for a walk, two for a blow, on(t, 12.0). The place scrolls. Who is hurt blinks",
        sound: "Chip, a tone for each jump, coin and hit",
        code: "look(\"pixel\"), shapes thick and simple, positions rounded to its size (8.0)",
    },
    Card {
        name: "PLATE FROM AN OLD ENCYCLOPEDIA",
        named: "engraving|encyclopedia|encyclopaedia|victorian|botanical|19th century|steampunk|etching",
        suits: "animal|fish|beetle|flower|science|inventor|balloon|sea monster|clock|history|anatomy|professor|octopus",
        bodies: "Exact and earnest, as if seen under glass: every scale, every button. The absurd is drawn with the same care as the true",
        faces: "Small, serious, whiskers and side light; animals look past us",
        line: "Fine parallel lines that follow the form, crossed in the shadow; dense and thin make all tones",
        colour: "One ink on yellowed paper, perhaps two washes put on by hand",
        place: "Empty paper with a thin ground, or a complete landscape in small behind it. Fig. 1, Fig. 2",
        letters: "Small italics below, with a number, Latin allowed",
        moves: "Parts of a print set in motion: only wheels, jaws, wings, stiff and polite; a hand turns the plate",
        sound: "MusicBox, Clarinet, a clock",
        code: "look(\"engraving\"), light from one side, .round() on everything; a.defocus never",
    },
    Card {
        name: "NEWSPAPER CARICATURE",
        named: "caricature|editorial cartoon|satire|sketch|scribble|scratchy",
        suits: "politic|money|bank|boss|doctor|judge|argue|bureau|lawyer|city|marriage|dog|waiter|critic|old man",
        bodies: "The head a third of the height, legs like matchsticks, the one feature of the person driven too far: nose, chin, belly, hump. Clothes hang and crease",
        faces: "All nose and brow; eyes are two scratches or a pair of glasses, bags under them, a mouth that slips to one side",
        line: "Nervous pen, several tries left standing, hatching where it is dark, blots",
        colour: "Black on white with one wash that goes over the line",
        place: "As little as the joke needs: a desk, a door, a hydrant; the rest fades out into white",
        letters: "One line in italics under the picture",
        moves: "The line boils a little, on(t, 8.0). Big gestures of hands, otherwise a stage on which two people miss each other",
        sound: "Stroll, Honky, a pen that scratches",
        code: "Look { line: 0.0, glow: 0.0, ..look(\"watercolor\") } and outlines of your own: two a.pen lines beside each other with noise by seed; bodies by hand (bodies.md)",
    },
    Card {
        name: "COVER OF A SPACE PULP",
        named: "pulp|retro sci-fi|retro futur|b-movie|1950s sci-fi",
        suits: "space|alien|rocket|planet|astronaut|robot|ufo|mars|moon|laser|monster|scientist|future",
        bodies: "Heroic and stiff: chest out, tight suit, bubble helmet; monsters of tentacles, one eye and a zip",
        faces: "Square jaw, open mouth of horror, light from below",
        line: "Hardly any, broad brush, hot edges",
        colour: "Acid green against orange, violet sky, ringed planets far too near",
        place: "Craters, domes, rockets with fins, three moons; everything tells a catastrophe at once",
        letters: "Leaning letters in perspective with three exclamation marks and a price",
        moves: "Poses held like covers, a sudden zoom, wobbling saucers on a thread one nearly sees",
        sound: "Synth, a wailing Flute or Choir, zaps",
        code: "Look { vivid: 1.35, glow: 1.4, line: 0.5, ..look(\"painted\") }, one lamp from below, .gloss(0.6) on helmets and hulls",
    },
    Card {
        name: "DEDRAW, the house style: ink line, brush and lamps",
        named: "dedraw|your style|like the examples|as in the examples|house style",
        suits: "",
        bodies: "Large heads, expressive hands, clothes with weight; the outline still says who it is",
        faces: "Large eyes with an iris and a dark upper lid, brows that act, a small mouth that opens wide",
        line: "Blue black ink of uneven thickness, thicker outside",
        colour: "Warm lamp against blue night, teal, brick, cream; dry brush where light meets shade",
        place: "Rooms and streets rich in things that tell stories, light that comes from a lamp one can see",
        letters: "Bold and friendly, one at a time",
        moves: "Sixty pictures a second, small start the other way, everything loose arrives later",
        sound: "Whatever the dice of `music` bring",
        code: "look(\"painted\"), examples/ramen.rs",
    },
];

/// How well a card answers the request: a style that is named counts more than any subject.
fn fits(words: &str, card: &Card) -> usize {
    let text = format!(" {} ", words.to_lowercase().replace(|c: char| !c.is_alphanumeric() && c != '-' && c != '\'', " "));
    let count = |list: &str| list.split('|').filter(|w| !w.is_empty() && text.contains(&format!(" {w}"))).count();
    count(card.named) * 100 + count(card.suits)
}
/// Three styles for a film: those the request names, then those its subject suits, the rest from dice. `ask` is the request in English, or `list`.
pub fn styles_for(ask: &str, seed: i32) -> String {
    if ask.trim() == "list" {
        return CARDS.iter().map(|c| format!("{}\n    ask for it with: {}\n", c.name, c.named.replace('|', ", "))).collect();
    }
    let house = CARDS.len() - 1;
    let mut order: Vec<(usize, i32, usize)> =
        CARDS.iter().enumerate().map(|(i, c)| (fits(ask, c), (hash(seed & 0xffff, i as i32, 23) * 1e6) as i32, i)).filter(|(k, _, i)| *i != house || *k >= 100).collect();
    order.sort_by(|a, b| b.cmp(a));
    let named = order.iter().take_while(|o| o.0 >= 100).count();
    let mut out = match named {
        0 => "No style is named. Three that this subject could have; the first ones suit it by a word, the rest come from dice. Take the one that makes the story stronger,\nor build your own from the seven questions in styles.md. What comes to mind first (ink line, brush, lamps) is what everybody gets: only if nothing here fits.\n".to_string(),
        _ => "Named in the request. Build it, and change two or three lines so that it is the style of this film and not of this card.\n".to_string(),
    };
    for (_, _, i) in order.iter().take(if named > 0 { named.min(3) } else { 3 }) {
        let c = &CARDS[*i];
        out += &format!("\n{}\n", c.name);
        for (k, v) in [
            ("bodies", c.bodies),
            ("faces", c.faces),
            ("line", c.line),
            ("colour", c.colour),
            ("place", c.place),
            ("letters", c.letters),
            ("moves", c.moves),
            ("sound", c.sound),
            ("code", c.code),
        ] {
            out += &format!("  {k:<8} {v}\n");
        }
    }
    out + "\nWrite the lines you keep into marks.md under \"style\": every frame is held against them. The bodies come first: with all colour taken away one must still see which style it is.\n"
}

#[test]
fn a_style_that_is_named_comes_alone_and_a_subject_brings_three() {
    let first = |ask: &str| styles_for(ask, 5).lines().filter(|l| CARDS.iter().any(|c| c.name == *l)).map(|l| l.split([' ', ',']).next().unwrap().to_string()).collect::<Vec<_>>();
    assert_eq!(first("an old fisherman argues with a seagull about a fish, as a 1930s rubber hose cartoon"), ["RUBBER"]);
    assert_eq!(first("an old fisherman argues with a seagull, as grim dark fantasy"), ["GRIM"]);
    assert_eq!(first("a fisherman as a cute picture book for toddlers"), ["PICTURE"]);
    assert_eq!(first("a cat in the style of dedraw"), ["DEDRAW"]);
    let free = first("an old fisherman argues with a seagull about a fish");
    assert!(free.len() == 3 && !free.contains(&"DEDRAW".to_string()), "{free:?}");
    let many: std::collections::HashSet<_> = (0..40).flat_map(|s| styles_for("a teapot", s).lines().filter(|l| CARDS.iter().any(|c| c.name == *l)).map(String::from).collect::<Vec<_>>()).collect();
    assert!(many.len() > 14, "dice bring only {} styles", many.len());
}
