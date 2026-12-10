# Maiden Ghost implementation plan

1. Audit the 19 owner PNGs as 72-pixel cells. Preserve per-cell placement and alpha, trim only trailing empty cells. Map idle/run/attack/skill/skill2/ult/hit/dead and supplementary hold/release tags. Use basic swipe, gain, departure, arrival, fear, touch and three shoulder effects on their respective events.
2. Implement AP basics, a match-scoped death counter, farthest legal target and a healing receipt for Ghostly Touch. Start Q at tick 12 and R at tick 18. R has a 180-tick host window. Select the eligible highest-AD host, isolate attachment and friendly-fire validation, and expose any unavailable behavior for owner review.
3. Bind eight localized cards to the actual actions. Use one vocal per committed action and a shared playback lock. Stop transient effects at release and on death.
4. Build the Windows DLL against ABI 13, validate assets/text and inspect the packaged tree. Test both lane sides, 5v5 and replay, checking 0/3/6 stacks and release after host death. Record exactly what the host proves.
