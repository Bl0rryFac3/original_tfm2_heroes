# Candidate verification

The Windows x64 DLL built against Stable ABI 13. The packaged 0.8.0 Windows game ran under Wine 10 on a virtual desktop. The first DLL failed the game's native loader, so the final cross-build statically links the unwind runtime. The game then accepted the enabled candidate on restart, displayed Maiden Ghost with her sprite, English cards, statistics and icons in Exhibition, and started a five-on-five MOBA with her in the blue top lane. The lane screenshot and draft screenshot are in this directory.

The supplied Goblin data targets an ally other than its caster for the native ultimate. Its host behavior provides an attachment reference. It provides no demonstrated enemy-friendly-fire order. The candidate asks the SDK to validate an ordinary basic against the host's nearest living ally. If the engine rejects the order, the host approaches that ally. There is no fabricated damage packet or alternate ultimate. Approval and a controlled damage/credit trace are required before shipping a different mechanic.

The automated package audit checks frame rectangles, animation tags, all three icon references, text markup in eight locales, sound cue remappings, WAV format and clip duration. The live test environment has no audio device. Vocal timing and gain still require listening. Native-language review, controlled Red/Blue lane measurements at 0/3/6 stacks, cleanse and early host death, same-team strike attribution and replay consistency are open. The visible-match audio gate allows match, spectate and replay origins. Unknown origins remain silent.

Reproduce the static checks with `python tools/verify.py`. Reproduce the UI check by enabling the mod, restarting into Exhibition, searching for Maiden Ghost during picks, drafting her and starting a MOBA match. Exhibition explicitly omits saved match recordings.

## Exhibition results

The blue-side 0.1.0 match reached the result screen at 09:19. Maiden finished at level 7 with 1/6/0 and 1,783 damage, shown as magic. This was a smoke test against a stronger opposing team. The red-side diagnostic match also reached the end-of-set replay, which displayed her stack indicators.

In the red-side trace, stack counts reached 1 through 6. Observed basic intervals were 55, 51, 48, 45, 42 and 40 ticks respectively. AP changed with both stacks and level, so this run only confirms live progression and the cap.

Possession started at tick 17,828 and released at 18,008 in the same fixture. The input validator rejected all 180 sampled same-team attack orders in that window, including a distance below one display unit. The host approached the nearby ally. The result reproduced across the trace's three simulation passes. The current tooltip describes this movement behavior. An alternate damage mechanic needs owner selection.

All three observed champion hits from Ghostly Touch reported zero immediate HP loss with 0.1.0. The 0.1.1 implementation uses a short-lived cast receipt, the attack callback and later target HP loss to determine the heal.

A blue-side diagnostic run of the updated logic observed three Ghostly Touch hits. The three applied HP losses were 78, 81 and 95. The mod submitted heals of 11, 12 and 14 HP respectively, rounded down. The observed loss and heal calculations repeated across the simulation passes. Shielded hits and the heal cap were outside this fixture. The Windows ZIP omits diagnostic logging.
