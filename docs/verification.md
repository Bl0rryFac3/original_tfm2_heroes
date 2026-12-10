# Candidate verification

The Windows x64 DLL built against Stable ABI 13. The packaged 0.8.0 Windows game ran under Wine 10 on a virtual desktop. The first DLL failed the game's native loader, so the final cross-build statically links the unwind runtime. The game then accepted the enabled candidate on restart, displayed Maiden Ghost with her sprite, English cards, statistics and icons in Exhibition, and started a five-on-five MOBA with her in the blue top lane. The lane screenshot and draft screenshot are in this directory.

Goblin’s native ultimate targets an ally and informed the host attachment. Candidate 0.1.0 tested native same-team basic attacks. Candidate 0.1.2 uses a separate spectral strike from Maiden Ghost through the engine’s physical skill damage path.

The automated package audit checks frame rectangles, animation tags, all three icon references, text markup in eight locales, sound cue remappings, WAV format and clip duration. The live test environment has no audio device. Vocal timing and gain still require listening. Native-language review, controlled Red/Blue lane measurements at 0/3/6 stacks, cleanse and early host death, the strike’s lethal scoring and saved replay consistency are open. The visible-match audio gate allows match, spectate and replay origins. Unknown origins remain silent.

Reproduce the static checks with `python tools/verify.py`. Reproduce the UI check by enabling the mod, restarting into Exhibition, searching for Maiden Ghost during picks, drafting her and starting a MOBA match. Exhibition explicitly omits saved match recordings.

## Exhibition results

The blue-side 0.1.0 match reached the result screen at 09:19. Maiden finished at level 7 with 1/6/0 and 1,783 damage, shown as magic. This was a smoke test against a stronger opposing team. The red-side diagnostic match also reached the end-of-set replay, which displayed her stack indicators.

In the red-side trace, stack counts reached 1 through 6. Observed basic intervals were 55, 51, 48, 45, 42 and 40 ticks respectively. AP changed with both stacks and level, so this run only confirms live progression and the cap.

Possession started at tick 17,828 and released at 18,008 in the same fixture. The input validator rejected all 180 sampled same-team attack orders in that window, including a distance below one display unit. The host approached the nearby ally. The result reproduced across the trace's three simulation passes. This was the 0.1.0 movement prototype. The owner subsequently approved the spectral strike.

All three observed champion hits from Ghostly Touch reported zero immediate HP loss with 0.1.0. The 0.1.1 implementation uses a short-lived cast receipt, the attack callback and later target HP loss to determine the heal.

A blue-side diagnostic run of the updated logic observed three Ghostly Touch hits. The three applied HP losses were 78, 81 and 95. The mod submitted heals of 11, 12 and 14 HP respectively, rounded down. The observed loss and heal calculations repeated across the simulation passes. Shielded hits and the heal cap were outside this fixture. The Windows ZIP omits diagnostic logging.

## 0.1.2 Possession

The owner approved one spectral strike while Maiden remains attached to the moving host. The attack can fire once per cast, after a 30-tick windup, against the closest living, targetable teammate of the host within 28 units. The native physical skill packet uses Maiden as the attacker and half of the host’s current Attack, rounded down. The host retains the three-second movement window. The strike uses the existing swipe effect at its target.

The first 0.8.0 Exhibition test used the ordinary match AI and logged attachment at tick 13,468. Over six samples Maiden’s coordinates matched the moving host’s exactly. The host moved from (180848, 83769) to (331593, 328031) across those samples. No eligible teammate came within range, and the cast released with the strike unused. The match view matched the server pre-simulation.

A later cast in the ordinary match landed once. The host had 124 Attack at tick 49,031, so the mod submitted 62 raw physical damage. The engine called Maiden’s attack callback for 29 damage and the victim’s HP went from 2,200 to 2,171. Maiden’s coordinates continued to match the host after the hit. Release occurred at tick 49,180 with the strike spent. The two server passes and the match view agreed. [Match view trace](evidence/possession-0.1.2-match.txt)

A separate fixture moved an enemy teammate into range and lowered its HP to probe lethal scoring. The first target recovered HP and the second remained at 1 HP, so this fixture did not confirm a lethal strike. The packaged DLL excludes the fixture and trace instrumentation.

## v1.0 ability audit and v1.0.1 targeting retest

Tested on TFM2 0.8.0 under Wine with diagnostic DLLs built from each version’s gameplay code. The audit logged engine callbacks, combat state, and ability outcomes. The installable ZIP excludes those diagnostics. [Selected combat trace](evidence/maiden-v1-ability-audit.txt)

| Ability | Observed in game |
| --- | --- |
| Basic attack | At 82 AP, the Deathmatch basic submitted 81 raw magic damage and resolved for 57. The match result showed Maiden’s damage as magic before she used any spectral strike. |
| Resentment | Reached six stacks. During the red-side MOBA, the basic interval dropped from 60 to 40 ticks without the later Deathmatch item modifiers. Maiden respawned at six stacks with the 40-tick interval intact. |
| Presence Behind | Landed behind enemy champions in both directions. The target moved away from the landing point, with Fear counting down from 60 ticks. Departure, arrival, and Fear cues queued. |
| Ghostly Touch | In the red-side MOBA, the target lost 83 HP and Maiden’s HP rose from 770 to 782. In the patched blue-side match, 66 HP lost produced 9 healing and 109 HP lost produced 16 healing. |
| Possession | Maiden’s coordinates matched the moving host while she was untargetable. One 193-point raw strike took 121 HP and used Maiden’s attack callback. One isolated-host cast released without a strike. The controlled buff cleared at release. |

The red-side v1.0 match view recorded 38 Presence Behind casts and five Possession casts that reached their effect with no eligible champion. Many of the original orders targeted lane units, and returning no AI override left those orders active. The v1.0.1 candidate restricts both slots to enemy champions and replaces unsafe casts with a validated Ghostly Touch, basic attack, or movement. In the blue-side candidate match, six blinks and three Possession casts committed, with no no-target effect failures in the match-view trace. Rosters and sides differed, so these counts describe each observed run.

The 5v5 viewer queued sound cues. Actual listening remains unverified on this environment. Deathmatch reported an unknown simulation origin, which the current sound gate suppresses.

A controlled v1.0.1 Deathmatch placed the host’s teammate in reach at 15 HP. At tick 78 the normal ability generated one 46-point raw physical strike. The combat callback reported 22 damage and the kill callback credited Maiden as the victim reached 0 HP at tick 79. The diagnostic fixture then dealt lethal damage to the host at tick 102. At tick 103 the host was dead, its control buff was cleared, and Maiden released, with both release visuals queued. The following tick reported two Resentment stacks from the two champion deaths.
