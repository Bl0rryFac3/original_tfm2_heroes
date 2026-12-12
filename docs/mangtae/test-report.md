# Mangtae Harabeoji v1.3.0 test report

Windows x64 candidate for Teamfight Manager 2 0.8.0, Stable ABI 13. The exact install ZIP was expanded into a clean `mods` directory and shown in the game as Original TFM2 Heroes v1.3.0 by Bl0rryFac3. Both champions appeared in the draft. The package uses the normal DLL, and the instrumentation was compiled separately.

## Stock 5v5 playtests

| Role and side | Match | Mangtae result |
|---|---|---|
| Blue Top | Rapid Storm vs. Eternal Siege, 8:25 | 0/4/1, 32 CS, 4,599 displayed damage |
| Red Support | Rapid Storm vs. Eternal Siege, 7:55 | 1/4/1, 3 CS, 3,317 displayed damage |

Both matches finished using the game’s normal movement, farm, attack and cast orders. The Support trace included champion and lane hits, the passive basic attack slow, and a W-to-Q sequence that enabled the full 20-unit pull. Normal Q pulled on legal ground. Some pulls stopped early on screened terrain. Burden reached two stacks in the natural Support match. A controlled run reached three stacks and +15 armor. Refreshing the same stun did not advance the stack count.

## Into the Sack

- The unmodified cooldown readout at cast was **1,140 ticks**. The 18-tick windup had already elapsed when the effect ran, leaving 1,122 ticks. The Support build’s item-adjusted cycle measured 1,085 ticks.
- Both natural Support locks lasted **300 ticks from confirmed capture to restored targetability** and dealt one physical release hit each. One stayed stationary. The other moved **8.348 units** before the route check parked the basket for the rest of the hold.
- In the controlled 5v5 case, the lock confirmed at tick **679** and released at **979**. Mangtae carried the captive **16.380 units**. One physical release packet hit the captive and exactly two other enemies received the 45-tick Fear. A separate forced carrier death stopped the capture early, skipped clean-release damage, and restored the captive’s targetability after the short lock expired.
- The carry variant uses a movement-speed penalty during travel to give the stock AI a heavy walking pace within the 24-unit limit. The occupied basket remains visible when a blocked path or the travel budget turns movement into a stationary hold. A controlled case stopped at 23.999 units and still released after 300 ticks. CC immunity prevented both banish and pull while the Q physical hit still landed.

## Art, sound and localization

- Both champions passed the animation bounds, action timing, icon transparency, audio remap, and eight-locale markup checks.
- The English and Korean draft screens showed all three 24-pixel icons, full tooltips, and the 19.0s base cooldown. The source and final ZIP contain the same animation and cue assets.
- The match-view trace accepted all four voice events and both ultimate sound effects. Server pre-simulation emitted no Mangtae voice or sound events. The capture and release cues were also located in the mixed PCM recorded from the Windows game’s audio output.
- The source archive includes the original supplied sheets, editable asset and audio generators, complete champion data, build instructions, and the Windows DLL. The install ZIP contains the installable mod folder.

## Balance to review

The two lane matches establish that Mangtae participates under stock TFM2 orders. They offer a small sample for judging the 5s hold and 19s cooldown. The Support test recorded two natural captures. Each restored the victim’s actions cleanly, with terrain screening affecting how far the basket moved.

Install ZIP SHA-256
`cce6a74eeeaa2e7e3017b9d8c982adb09a62dbecf9b76c169876c8e4ab29dcdf`

## v1.3.1 display names

I extracted the v1.3.1 Windows x64 ZIP into separate clean English and Korean mod folders and opened the TFM2 0.8.0 Exhibition draft under Wine. Both the roster tile and the champion detail panel showed [Sack Man in English](../evidence/sack-man-1.3.1-en.png) and [망태 할아버지 in Korean](../evidence/sack-man-1.3.1-ko.png).

Only the English display name changed in the localization data. All eight skill cards, the internal champion ID and gameplay are unchanged. The mod description no longer hardcodes the champion names, and the native library was rebuilt for the new version.

v1.3.1 install ZIP SHA-256
`cc416026a48da4ed9947d8ece226fda6041359ce49cc8b93e0d5ba9ea0227e84`
