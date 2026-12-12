# Original TFM2 Heroes v1.3.2 • Windows x64 candidate

**Author** Bl0rryFac3
**Baseline** v1.3.1 at 402638811bd9fd892ca1f1eaaa9c24d73aea9012
**Game** Teamfight Manager 2 0.8.0, Windows executable under Wine, virtual 1280 × 720 display. A native Windows desktop and Steam launch remain unverified.

## Package and UI

The extracted release candidate contained one original_tfm2_heroes directory and 128 files. Its paths matched the public ZIP. Six files changed, covering three icons, champion.i18n, mod.mod_info and the rebuilt DLL. The native gameplay source, stock decision making, balance, animations and in-world effects match v1.3.1. The Windows build used the locked release profile without demonstration or tracing features.

ZIP SHA-256
`d34d3a40fd1bce2fa901cae2b2cd429d2d4206c545afcc1673edee9af83cfbe8`

Fresh mod directories loaded both champions in English and Korean. The English match panel and both draft cards showed the new icons. The three slot cooldowns read 8, 7 and 19 seconds. The clean English build entered an Exhibition match. The version and author were checked in the extracted metadata and the version was checked in the compiled binary.

All eight draft languages were opened in the game. English, Korean, Japanese, Simplified Chinese, Traditional Chinese, French, Russian and Vietnamese showed all three active skills with no visible clipping at the tested size. Automated checks covered all five names per language, label keys, quantities and balanced colors. English and Korean passive and ultimate wording changed. Other translations were preserved. The draft has no fourth passive skill slot. The combat hover shows the same three active icons. Native player labels can overlap during capture and melee.

## Icon review

Compared the same slots for Executioner, Strongman, Hammerer and Goblin. The 24 × 24 RGBA images retain transparent edges and hard pixel clusters. Snatch gains a larger hand and cuff in place of a narrow hook. Rattle uses a side view of wicker with sound waves in place of the loop. The ultimate has an open rim and paired eyes instead of two tiny dots on a box. Pixel coverage changed from 36% to 47%, 47% to 46%, and 52% to 62% respectively. A separate 50% shade test checks low contrast. The live panels tested here displayed cooldown numbers without a timed mask. The three existing overhead diamonds were legible at maximum stacks and were preserved.

## Gameplay evidence

The recording used an isolated v1.3.1 Exhibition harness, separate from the candidate install tests. It positioned players, scheduled valid unlocked actions and supplied three stuns to activate Burden. The original event handlers, damage, cooldowns and sprites ran in the Windows game. The normal and empowered pulls moved the target 12 and 20 units. Rattle slowed two champions by 30% for 75 ticks. Burden reached 5, 10 and 15 armor, refreshed at each gain, and a champion basic hit applied the 20% slow for 36 ticks.

The main hold began at tick 13709, followed the carrier for 20.074 units and ended at 14009. At 60 ticks per second, that is 5 seconds. The captive was untargetable during the hold. The trace recorded one successful release damage event and Fear for 45 ticks on two other enemies. The separate distance-limit shot invoked the capture handler early in a controlled exhibition. It reached 24 units at age 85 ticks and left the occupied basket in place until release. Only the labeled cast detail is slowed. The main carry is a single shot timed to the in-game clock. The editable archive retains the session recordings and cut data.

## Media checks

The twelve PNG and GIF files include the requested eight and four refreshed Maiden Ghost exports. The source uses the original logo and exact skill PNGs. Checked the Korean font subsets, rendered captions and line breaks, native-size icons, the first and last GIF frames, infinite looping, equal language-pair durations and a size under 10 MiB each. The collection and guide now describe uncapped Resentment. Both damage components of Possession gain 8% of their base per stack. Maiden Ghost reuses the earlier series footage.

This is a presentation patch. The controlled footage illustrates skill effects and does not measure win rate, autonomous targeting frequency or balance. No public release has been authorized.
