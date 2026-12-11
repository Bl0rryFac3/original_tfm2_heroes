# Mangtae Harabeoji implementation plan

Hero 02 for TFM2 0.8.0 on Windows x64, Stable ABI 13. The candidate builds on Maiden Ghost v1.2.3. The approved ultimate uses a 300-tick hold and 1,140-tick cooldown at 60 game ticks per second.

## Source art and timing

The owner supplied 18 RGBA sheets. All use 72 × 72 right-facing cells. Most sheets are 216 × 216. Walk is 288 × 288, with thirteen authored cells and three trailing blanks. Preserve the source pixels and row-major frame order. Foot anchor at x=36, y=57 for body motion, with authored foot shifts preserved. VFX use local anchors fitted to their action and placement. Inspect both game facings.

| Source | Cells | Action and contact |
|---|---:|---|
| mangtae-idle, walk | 9, 13 | Idle 66 ticks, walk 52 ticks. |
| mangtae-basicattack, sackswing-vfx | 9, 8 | Body 36 ticks. Physical hit at tick 17, first forward basket frame, with impact on target. |
| mangtae-passive, cryingburden-vfx | 9, 7 | Gain pulse on confirmed new Burden. Keep the separate one-to-three marks visible for the active stack window. Do not interrupt another body action on gain. |
| mangtae-skill1, basketsnatch-vfx | 9, 9 | Body 36 ticks, rope fully extends from tick 10. Physical hit and short timed pull begin together. |
| mangtae-skill2, basketrattle-vfx | 9, 8 | Body 36 ticks, rattle and cone resolve at tick 16. |
| mangtae-ultcapture, ultcapture-vfx | 9, 9 | Body 40 ticks, capture at tick 18. Fire the pickup cue after the enemy's lock is observed. |
| mangtae-ultcarry, ulthold-vfx | 9, 9 | Carry loop and occupied-basket eyes follow the carrier. Use short refreshed visual pulses on the stationary fallback. |
| mangtae-ultrelease, ultrelease-vfx | 9, 9 | Release artwork and burst begin when the victim is targetable and the release effects resolve. |
| mangtae-hit, death | 9, 9 | Body tags hit and dead, 18 and 54 ticks. |

No finished icons, separate portrait, sound effects or voice recordings were present. Derive the portrait from the owner’s idle sprite and use original 24-pixel skill icons. Produce wicker, rope, and spectral cues plus four original voiced cues. Record the synthesis method and audit mono 22,050 Hz PCM, clip duration, remaps, and visible-match audio gating.

## Engine integration

1. Register a distinct data champion, native effects, and passive. Keep ordinary movement and action decisions with TFM2's stock AI. Reuse the mod's native terrain and visual APIs. Use stock entity targets and revalidate at the effect.
2. Implement Burden as per-champion CC-onset tracking and one synchronized stack buff. Gate gains every 90 ticks, refresh a 300-tick duration, and clear state on death. Filter by range and visibility at onset. Check negative movement buffs and Fear for Q's enhanced pull.
3. Limit Q displacement, W’s cone and R’s release to one deterministic resolution each. Use sampled paths and tower-entry checks for displacement. Keep the 24-unit carry budget independent of the 300-tick lock. A heavy carrying pace helps the caster stay within that budget. Test a visible stationary hold if the terrain, speed, or carry budget ends travel before expiry.
4. Use short native locks refreshed by the active capture so cleanup stops refreshing promptly. Prevent duplicate ownership, suppress lock on immune targets, and restore targetability before the release hit. Check carrier death, capture loss, map walls, tower boundaries, and overlap with Maiden Ghost.
5. Add eight localized cards and check color tags, numerals and live English and Korean sizing. Use the final skill timings and effects in all cards.

## Verification and handoff

Build a clean candidate, verify both champions and all references, then test ordinary 5v5 Top and Support matches and controlled displacement, CC-onset and release cases. Record the clean hold and cooldown in ticks. Review a normal-speed pickup through release clip and an in-game three-icon screenshot. Archive the exact install ZIP, its reproducible source and build instructions, test report, and evidence together in the Original Heroes Dropbox docs folder.
