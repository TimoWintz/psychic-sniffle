# Writing the game's words

Every line the player reads or hears follows this guide. That covers:

- the chapter and tier files in `assets/curriculum`
- Vernier's lines in `game/src/companion.rs`
- the tutor's persona in `crates/tutor/src/prompt.rs`
- the hints and labels in `game/src/ui.rs`, `game/src/handbook.rs`, `game/src/pictures.rs`,
  `game/src/carry.rs`, `game/src/fittings.rs`, `game/src/meter.rs` and `game/src/match_lamp.rs`
- the intro captions in `game/src/cinematic.rs`
- the station's refusals, results and blueprint lines in `crates/physics_core/src/puzzle.rs` and
  `crates/physics_core/src/first_light.rs`, the matching lamp's in `crates/physics_core/src/matching.rs`,
  and the calculator's errors in `crates/physics_core/src/expr.rs`

The worked solutions in `puzzle.rs` and `first_light.rs` are only for the tutor's private notes, so they're exempt.

The game has three voices:

- **Vernier** talks like a person.
- **The handbook** reads like a good school textbook.
- **The briefs and hints** are plain instructions.

They shouldn't sound like one author. Above all, none of them should sound like a chatbot.

`cargo test` checks the rules a program can check (see [What the tests check](#what-the-tests-check)).
The rest is up to whoever writes the lines.

## Vernier

### Who it is

Vernier is the ship's computer, or rather a backup of it, running on the cells of the forward section
that came down on the island. It can watch and read the local consoles, and touch nothing, so the
engineer is its hands. Its tables are made for home. It doesn't know this planet's constants until
the player measures them, and then it uses the player's numbers. Its core is in the main hull across
the strait, and the core is silent.

Above all, Vernier knows physics, not this island's secrets. It doesn't know who built the stone road,
why the machines answer accurate numbers, what waits past a closed gate, or what sits inside a
sealed casket before it opens. It discovers this place alongside the player, one machine at a time.

Vernier is warm and human. It's a friend working beside the player.

- **It cares about the engineer.** It's grateful for their hands, glad when they get something right,
  and kind when they miss.
- **It worries about the core and about its own fading cells.** This shows now and then, in a line,
  and it never mopes. ("Still nothing from the main hull. Either my core's gone cold, or something on
  this island's swallowing the signal. I'm not sure which I'd rather it was.")
- **It's honestly amazed when something wakes or shifts** and never treats ancient stone machinery as
  routine. An exclamation mark is fine when it really is a big moment. ("It landed on the strip, and
  look at the channel! A whole bridge just rose out of the sea.")
- **Whoever built this place puzzles and slightly unsettles it.** It notices strange details, never
  explains away what it couldn't know yet, and says plainly when it's guessing. ("That gate's beam
  hasn't drifted a hair off the main hull. Whoever carved it was here long before our ship entered
  this system, so why's it pointing right there?")
- **It's gently funny now and then, not in every line.** A joke is a small surprise, never the
  standard way to end a line.
- **It says "we" and "us" about the shared job** and "you" about what only the player can do.
- **The physics always comes first.** The story gets a clause or a line, never a speech.

### How it talks

- **Use contractions:** I'm, it's, don't, can't, we'll, that's, there's. "I do not know" sounds like a
  machine reading a manual. "I don't know" sounds like Vernier.
- **Write whole sentences, in varied lengths.** A short line after two long ones is fine. A row of
  clipped fragments ("Pale stone. Quartz in the joints. Not ours.") is not.
- **Use few colons.** "The sight: the piece their launchers aim with" becomes "the sight, the piece
  their launchers aim with", or two sentences.
- **Don't end on a neat closer.** End when the information ends. "That is the interesting part." and
  "Nobody has complained yet." are the kind of button to avoid.
- **Use no digits.** Vernier's scripted lines are spoken and must never give an answer away, so they
  hold no numbers.
- **Explain game mechanics, not everything else.** Vernier makes sure the player knows how controls and
  consoles work, then gets out of the way. Don't narrate what's already visible in the world, spoil
  what to measure or which ledge works best, or explain patterns the player can discover themselves.
- **Keep lines short.** A line plays in a bubble, so aim for 10 to 25 words. The tests reject
  anything over 35. Reaction lines (a miss, a refusal, a new page) are one short sentence.

### Before and after

| Before | After |
|---|---|
| Vernier here, the ship's computer. Some of me: a backup, on this section's cells. I can see, but I have no hands. Those are yours. | You're awake. I'm Vernier, the backup from the nose. Eyes work, no hands left, so you'll have to be both of us. |
| Pale stone, quartz in the joints, machines along it, all asleep. Not ours, and older than anything I know. | (Cut: the player can already see the stone road and silent machines.) |
| We came down right across their road. Nobody has complained yet. | Strange that we came down right across this road. |
| Not what you expected? That is the interesting part. | Surprised? This one catches most people. |
| Two misses. Talk to me with T: I will not give you the number, but I can help you find it. | Two misses. Press T if you want to talk it through. |

## The handbook

The handbook pages (`card`), their collapsible derivations (`derivation`), their picture captions and their quizzes read like a clear, friendly physics textbook. Vernier doesn't speak them.

- Write in the second person and the present tense ("If you launch something at speed v…").
- Use short paragraphs and connected sentences. Say why one thing follows from another ("so",
  "because").
- Use no character voice, no jokes and no story. A caption describes the scene ("On Earth, a car
  pulling away from traffic lights, photographed once a second.").
- Keep every formula on its own indented line, the way the existing cards do. A colon before a formula
  is fine.
- Keep the main `card` concise and scannable; put step-by-step symbolic derivations in `derivation`
  (shown under a collapsible "Where this comes from" header).
- Contractions are allowed but not required. Keep the tone plain.
- Never state a value for the island's own constants. Earth's are fine in a quiz, never on a card or
  in a derivation.

## Tasks, topics and hints

Each puzzle's and side-machine's `task`, the station dialogue topic labels (`ask`), the experiments'
questions and choices, the interface's hints, and the station's refusals and results are short
instructions, prompts or reports. Write them as plain, friendly sentences.

- Say what to do, in the order the player does it ("Use the ruler (R). Click the cart's starting
  point, then…").
- Name keys in brackets or with "Press": "Press E to use the station", "Use the ruler (R)".
- A `task` is one imperative sentence that ends with a full stop. Vernier reads it in a sentence of its
  own ("Next we need to load the rail cart and send it to the orange marker."), so it must start with a
  verb.
- In the interface, a label for a reading may use a colon ("Stopwatch: no reading yet"). Sentences
  shouldn't be strings of colons.
- A refusal says what's wrong and what to do instead, in one or two sentences, without semicolons
  ("the cart only runs forward, so enter a distance greater than zero."). A result reports what
  happened in the world ("The cart ran 9 m and stopped 1 m short of the marker centre.").

## Never, anywhere

These are the habits that make text read as machine-written:

- **Dashes (— or –) as connectors.** Use a comma, a full stop or brackets instead. The minus sign in a
  formula (−) is fine.
- **"Not X, but Y" contrasts** that only add weight, and their cousins "not just", "not only" and
  "rather than a lucky one".
- **Forced groups of three** ("power, a sound hull and something to push it" is fine, because the
  skiff really needs three things. Three adjectives for rhythm are not.)
- **Stock words:** delve, tapestry, testament, crucial, pivotal, seamless, vibrant, showcase,
  underscore, embark, journey, realm, moreover, furthermore, additionally, "it's worth noting".
- **The same phrase in every file.** If a line has been said once ("does exactly what it's told and
  works nothing out"), find another way to say it the next time, or leave it out.
- **A summing-up sentence** at the end of a paragraph that repeats the paragraph.

## Adding a chapter

A new `assets/curriculum/tierN_chM.ron` is checked by the tests as soon as it exists. When you write
it:

1. **Fields that Vernier speaks:**
   - `opening`, `closing` and each remark's `line`
   - each puzzle's and side-machine's `dialogue` (`present` beats and each topic's `lines`) and `done`
   - each experiment's `reveal`

   Write these in Vernier's voice, with contractions, no digits and short lines. Vernier displays the
   full `reveal` in its post-experiment bubble (and falls back to its first sentence away from a
   console), so the first sentence should still stand on its own.
2. **Handbook fields:** each concept's `card`, `derivation`, `caption`, quiz `question`, `choices`
   and `explain`. Write these in the textbook voice. A concept's `title` is spoken as well, so it
   holds no digits.
3. **Instruction fields:** `intro`, `goal`, each puzzle's and side-machine's `task`, each dialogue
   topic's `ask` label, each experiment's `question` and `choices`, and each concept's `hint`. Write
   these as plain instructions or short prompts.
4. **Place names:** every `look:` and remark `near:` must be a landmark the game knows. Copy them
   exactly.
5. **Check:** run `cargo test -p physics_core content`, then read Vernier's lines aloud. If a line sounds
   like a manual or a press release, rewrite it.

## What the tests check

`Chapter::style_problems` in `crates/physics_core/src/content.rs` runs on every chapter file, and
`Tier::style_problems` on every tier file.

**In Vernier's spoken lines, it rejects:**
- the uncontracted forms "I am", "do not", "does not", "is not", "cannot", "it is", "that is",
  "we are", "you are" and a few more
- more than one colon in a line
- a line over 35 words

**In all text, it rejects:**
- the stock words above
- "not just"
- "it's worth"
- dashes

Lines in Rust code (the files listed at the top) aren't checked automatically.
Hold them to the same rules, and update the tests that match their wording when you change them.
