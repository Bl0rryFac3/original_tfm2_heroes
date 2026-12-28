# Original TFM2 Heroes

Adds 12 champions to Teamfight Manager 2, with custom skills, animations and sound effects.

**[Download v1.13.0 for Windows x64](https://github.com/Bl0rryFac3/original_tfm2_heroes/releases/download/v1.13.0/original_tfm2_heroes_v1.13.0.zip)** · [Release notes](https://github.com/Bl0rryFac3/original_tfm2_heroes/releases/tag/v1.13.0) · [Gameplay](docs/showcase/v1.13.0/README.md)

![Archmage, Golem, Xenomophobic, Biker and Gravity Mage](docs/showcase/v1.13.0/New-Champions.png)

## Installation

For **Teamfight Manager 2 v0.8.0** on Windows x64.

1. Close the game. Back up your saves and move any older `original_tfm2_heroes` folder out of `mods`.
2. Extract the [Windows ZIP](https://github.com/Bl0rryFac3/original_tfm2_heroes/releases/download/v1.13.0/original_tfm2_heroes_v1.13.0.zip) into the game's `mods` folder. Choose the mod under **Assets**. GitHub's **Source code** downloads are for development.
3. Enable **Original TFM2 Heroes** in **Mods**, restart the game and check the version in the mod list.

If the champions are missing from the draft, check for a second folder around the mod. These two files should be side by side.

```text
mods/original_tfm2_heroes/mod.mod_info
mods/original_tfm2_heroes/original_tfm2_heroes.dll
```

## Champions

The first five are new since v1.8.0. Select a name for the full kit or a GIF to watch a fight.

| Champion | Position | Clip |
| --- | --- | --- |
| [**Archmage**](#archmage) | Mid | [GIF](docs/showcase/v1.13.0/Archmage.gif) |
| [**Golem**](#golem) | Top / Support | [GIF](docs/showcase/v1.13.0/Golem.gif) |
| [**Xenomophobic**](#xenomophobic) | Jungle / Top | [GIF](docs/showcase/v1.13.0/Xenomophobic.gif) |
| [**Biker**](#biker) | Top / Jungle | [GIF](docs/showcase/v1.13.0/Biker.gif) |
| [**Gravity Mage**](#gravity-mage) | Mid | [GIF](docs/showcase/v1.13.0/Gravity-Mage.gif) |
| [**Librarian**](#librarian) | Jungle / Top | [GIF](docs/showcase/v1.13.0/Librarian.gif) |
| [**Blood Knight**](#blood-knight) | Top / Jungle | [GIF](docs/showcase/v1.13.0/Blood-Knight.gif) |
| [**Soul Escort**](#soul-escort) | Mid / Jungle | [GIF](docs/showcase/v1.13.0/Soul-Escort.gif) |
| [**Ace**](#ace) | Bottom | [GIF](docs/showcase/v1.13.0/Ace.gif) |
| [**Brewmaster**](#brewmaster) | Support | [GIF](docs/showcase/v1.13.0/Brewmaster.gif) |
| [**Sack Man**](#sack-man) | Top / Support | [GIF](docs/showcase/v1.13.0/Sack-Man.gif) |
| [**Maiden Ghost**](#maiden-ghost) | Mid / Jungle | [GIF](docs/showcase/v1.13.0/Maiden-Ghost.gif) |

[Full roster](docs/showcase/v1.13.0/Roster.png) · [Watch the five new champions](docs/showcase/v1.13.0/New-Champions.gif)

## Skills

Cooldowns are in seconds before reductions. Damage is listed before defenses. AP means Ability Power. The new champions learn their skills at levels 1, 3 and 5.

### Archmage

Every hit from a spell lowers Magic Resist. A full volley reaches the cap.

AP mage · Mid · 900 base HP · [Watch](docs/showcase/v1.13.0/Archmage.gif)

<details>
<summary>Skills and cooldowns</summary>

![Archmage skill icons and cooldowns](docs/showcase/v1.13.0/Archmage.png)

Starlight Bolt deals 100% Attack as magic damage. Only skill hits apply Arcane Corrosion. Each stack removes 5% Magic Resist for 6s. Hits refresh the timer. The shield above the target turns gold at six stacks.

- **Arcane Spheres** (5s) Stand still and fire six spheres over 1.5s. Each deals 30 + 25% AP. Interrupting the cast stops the remaining shots.
- **Mana Bind** (12s) Deal 70 + 60% AP and root the target for 1.5s.
- **Transcendent Sphere** (60s) An orb follows Archmage for 3s and fires up to ten shots for 50 + 40% AP each. He can move, attack and cast while it fires.

</details>

### Golem

Reels in a champion. At 200 Armor, his slam launches enemies.

Tank · Top / Support · 1,150 base HP · [Watch](docs/showcase/v1.13.0/Golem.gif)

<details>
<summary>Skills and cooldowns</summary>

![Golem skill icons and cooldowns](docs/showcase/v1.13.0/Golem.png)

Stone Fist deals 100% Attack as physical damage. Living Stone checks Armor when the hit lands. Blue seams appear at 200 Armor and a crest at 500.

- **Earthquake** (6s) Slam a 90° arc for 60 + 70% Armor. Stun for 1s. At 200 Armor, knock enemies airborne instead.
- **Grab** (12s) Pull the first champion caught into melee range. A completed pull grants a shield equal to 12% of the target's max HP for 5s.
- **Rumbling** (60s) Leap and deal 120 + 80% Armor on landing. Launch nearby enemies for 1s, increasing to 2s at 200 Armor and 3s at 500.

</details>

### Xenomophobic

Grows a claw at three Biomass. Host Failure unlocks all three mutations early.

Fighter · Jungle / Top · 950 base HP · [Watch](docs/showcase/v1.13.0/Xenomophobic.gif)

<details>
<summary>Skills and cooldowns</summary>

![Xenomophobic skill icons and cooldowns](docs/showcase/v1.13.0/Xenomophobic.png)

Failing Containment grants one Biomass per level after the first, one at 15 CS and one for the first kill or assist. Upgrades at 3, 6 and 9 survive death. Infected Strike deals 100% Attack. At three Biomass every third eligible hit deals an extra 45% Attack and splashes 40% Attack onto up to two nearby enemies.

- **Get It Off!** (7s) Deal 45 + 60% Attack, then 25 + 40% after 3s. Recover 25% of the primary champion's lost HP from the bite, half against minions and regular camps. At six Biomass, bite up to two more targets for 35 + 45% Attack.
- **Rejection Reflex** (10s) Lunge if needed, deal 70 + 75% Attack nearby and slow by 30% for 1.5s. At nine Biomass the radius grows, the slow rises to 40% and the bite mark echoes half damage. Overlap hits once.
- **Host Failure** (55s) Deal 80 + 60% Attack around the host. Gain every mutation, 25% attack speed and 15% move speed. Claws trigger every other hit for 6 to 7.5s. When it ends, return to the latest permanent form.

</details>

### Biker

Builds Heat over time and calls in four riders to cut across the fight.

AD bruiser · Top / Jungle · 1,000 base HP · [Watch](docs/showcase/v1.13.0/Biker.gif)

<details>
<summary>Skills and cooldowns</summary>

![Biker skill icons and cooldowns](docs/showcase/v1.13.0/Biker.png)

Engine Overheat builds 2 Heat each second alive, 20 on Full Throttle and 30 on Death Drift. Motorcycle Ram deals 80% Attack. At 100 Heat the next ram that hits a champion deals 120% Attack and stuns for 1s. Hitting minions keeps the charge. Death clears it.

- **Full Throttle** (5s) Charge the champion with the lowest max HP in reach. Deal 90 + 60% Attack, stun for 1.5s and top up the shield to 10% of Biker's max HP.
- **Death Drift** (5s) Slide through enemies for 100 + 70% Attack each. Slow champions by 20% for 2s.
- **Gang of Riders** (30s) Five riders cross in a star. Each champion can take up to two hits for 150 + 80% Attack each. The first pushes and slows by 30% for 1.5s. Fire lasts 3s, slows by 15% and deals 12 + 5% Attack as magic damage per half second of exposure.

</details>

### Gravity Mage

Black Hole pulls enemies in twice before the explosion.

AP mage · Mid · 900 base HP · [Watch](docs/showcase/v1.13.0/Gravity-Mage.gif)

<details>
<summary>Skills and cooldowns</summary>

![Gravity Mage skill icons and cooldowns](docs/showcase/v1.13.0/Gravity-Mage.png)

Orbit Shard deals 100% Attack. Gravitational Field slows enemies hit by damaging skills by 20% for 2s. Further hits refresh the timer. Basic attacks do not slow.

- **Gravity Sphere** (5s) The sphere bursts on the first enemy, dealing 120 + 100% AP to the target and nearby enemies. Minions can intercept it.
- **Gravity Collapse** (12s) After 0.4s, deal 80 + 70% AP and stun for 1s.
- **Black Hole** (60s) Create a fixed field for 3s. Each second deals 80 + 45% AP. The first two pulses pull enemies up to 10 units each. The third adds 200 + 100% AP. The field closes early if Gravity Mage dies.

</details>

### Librarian

Roots enemies with a shelf and sends a book cart down the jungle path.

AP fighter · Jungle / Top · 1,000 base HP · [Watch](docs/showcase/v1.13.0/Librarian.gif)

<details>
<summary>Skills and cooldowns</summary>

![Librarian skill icons and cooldowns](docs/showcase/v1.13.0/Librarian.png)

- **Book Swipe** (Basic) A heavy book deals 85% Attack + 50% AP as magic damage. Her base attack interval is 1s.
- **Book Slam** (Skill 1 · 5s) Strike one enemy for 90 + 80% AP magic damage and stun for 0.75s. Works on jungle camps.
- **Bookshelf** (Skill 2 · 11s) Place a shelf behind a champion for 4s. It has 260 + 60% AP health. Each enemy champion is rooted for 0.6s on first contact. They can walk through afterward. Destruction deals 70 + 60% AP magic damage nearby. Natural expiry is harmless.
- **Runaway Book Cart** (Ultimate · 45s) Travel up to 96 units. The first wall or enemy champion triggers 125 + 75% AP magic damage nearby. Only a direct champion hit adds 75 + 45% AP and a 1.25s stun. Scattered books slow enemies on them by 30% for up to 3s. Leaving ends the slow. Returning reapplies it for the time left. A clean miss leaves no books.

</details>

### Blood Knight

Swings faster at low HP and pulls enemies into sword range.

Fighter · Top / Jungle · 975 base HP · [Watch](docs/showcase/v1.13.0/Blood-Knight.gif)

<details>
<summary>Skills and cooldowns</summary>

![Blood Knight skill icons and cooldowns](docs/showcase/v1.13.0/Blood-Knight.png)

- **Greatsword Strike** (Basic) Deal 100% Attack as physical damage. Gain 22 Attack per level, reaching 342 at level 12 before bonuses.
- **Bloodthirst** (Passive) Each 1% missing HP grants 0.5% attack speed and 0.25 percentage points of Life Steal. Round each total down. At half HP that gives 25% speed and 12 points of Life Steal. Healing reduces both bonuses.
- **Blood Sword** (Skill 1 · 6s) Sweep a 120° arc for 60 + 110% Attack as physical damage. Heal for 20% of HP removed from champions and 10% from minions and regular monsters. Shield damage gives no healing.
- **Blood Chain** (Skill 2 · 10s) Deal 40 + 50% Attack as physical damage to a champion. Pull them up to 36 units toward him, then stun for 1s.
- **Blood Frenzy** (Ultimate · 60s) For 8s, gain 25% Attack, 30% attack speed and 15 percentage points of Life Steal. This stacks with Bloodthirst. As he recovers, the missing-HP bonus shrinks while Frenzy keeps running.

</details>

### Soul Escort

Hunts wounded champions and chains one in place.

Assassin · Mid / Jungle · 900 base HP · [Watch](docs/showcase/v1.13.0/Soul-Escort.gif)

<details>
<summary>Skills and cooldowns</summary>

![Soul Escort skill icons and cooldowns](docs/showcase/v1.13.0/Soul-Escort.png)

- **Brush** (Basic) A close brush stroke deals 32 + 70% AP magic damage.
- **Death Ledger** (Passive) Mark visible enemy champions below 35% HP. Direct hits add 12 + 12% AP magic damage against a mark. A marked kill or assist cuts both normal cooldowns by 1.5s, once per second.
- **Death Writ** (Skill 1 · 6s) Deal 65 + 65% AP magic damage. Champions lose 8 Magic Resistance for 3s. Up to two nearby minions or regular monsters take half base damage.
- **Soul Lantern Step** (Skill 2 · 8s) Blink through the nearest safe mark for 70 + 60% AP magic damage. If the enemy is isolated or Feared, two flame pulses at their position each deal 20 + 10% AP to up to three targets. Without a safe mark, flash in place for half base damage and a 4s cooldown. Both slow by 25% for 1s.
- **Escort to the Underworld** (Ultimate · 36s) Restrain one champion for 2s. They stay targetable but cannot move, attack or cast. A broken chain cancels the finish. If it holds, pull up to 24 units and deal 100 + 50% AP magic damage. Up to two other nearby enemy champions flee for 0.6s.

</details>

### Ace

Throws from the back line. Every three takedowns improve his pitch.

Ranged carry · Bottom · 900 base HP · [Watch](docs/showcase/v1.13.0/Ace.gif)

<details>
<summary>Skills and cooldowns</summary>

![Ace skill icons and cooldowns](docs/showcase/v1.13.0/Ace.png)

- **Fastball** (Basic) Pitch a baseball for 100% Attack as physical damage.
- **Windup** (Passive) Every three champion kills or assists grant 3% Attack and attack speed for the rest of the match. Up to nine stacks (+27%). Progress survives death.
- **Play Ball!** (Skill 1 · 9s) For 3s, gain 15% movement speed. Basics deal an extra 24% Attack as physical damage to the primary target, excluding towers.
- **Three Up, Three Down** (Skill 2 · 15s) Heal 150 HP. For 6s, basics that hit a champion send a ball to each of up to two other champions within 30 units of the first. Each extra ball deals 133% Attack as physical damage.
- **Perfect Game** (Ultimate · 60s) For 6s, boost both normal skills and existing Windup bonuses by 33%. Slow enemies within 50 units by 18%. New Windup progress applies afterward. At nine stacks, the bonus rises from 27% to 36% during the boost. A fresh cast of Three Up, Three Down heals 200 HP. The target limit stays at three.

</details>

### Brewmaster

Feeds a teammate and raises a toast that lowers enemy defenses.

Melee support · Support · 1,000 base HP · [Watch](docs/showcase/v1.13.0/Brewmaster.gif)

<details>
<summary>Skills and cooldowns</summary>

![Brewmaster skill icons and cooldowns](docs/showcase/v1.13.0/Brewmaster.png)

- **Mug Swing** (Basic) A close-range hit deals 100% Attack as physical damage.
- **Craft Beer** (Skill 1 · 7s) Heal another allied champion for 90 + 55% AP and give them 25% attack speed for 3s. Brewmaster cannot serve himself.
- **Well-Grilled BBQ** (Skill 2 · 12s) Heal another allied champion for 110 + 65% AP. Block new pulls, grabs and knockbacks for 1.25s. Existing control stays in place.
- **Cheers!** (Ultimate · 30s) At the clink, Brewmaster and all eligible champions within 60 units gain 15% attack speed for 4s. Only enemies lose 12 Armor and 12 Magic Resistance for those 4s. Leaving the area keeps the effect. Craft Beer and Cheers! together add 40 percentage points of attack speed.

</details>

### Sack Man

Snatches one champion and carries them away from the fight.

Tank · Top / Support · 1,150 base HP · [Watch](docs/showcase/v1.13.0/Sack-Man.gif)

<details>
<summary>Skills and cooldowns</summary>

![Sack Man skill icons and cooldowns](docs/showcase/v1.13.0/Sack-Man.png)

- **Sack Swing** (Basic) Swing the basket for 100% Attack as physical damage.
- **Crying Burden** (Passive) New hard control on a visible enemy champion within 50 units grants a stack, once per 1.5s. Each adds 5 Armor for 5s, up to three. Gains refresh the timer. While active, basics slow champions by 20% for 0.6s.
- **Basket Snatch** (Skill 1 · 8s) Deal 45 + 70% Attack as physical damage. Pull one champion up to 12 units, or 20 if already slowed or Feared.
- **Basket Rattle** (Skill 2 · 7s) Deal 55 + 80% Attack as physical damage in a cone and slow enemies by 30% for 1.25s.
- **Into the Sack** (Ultimate · 19s) Capture one enemy champion for 5s. They cannot act or be targeted. Travel up to 24 units. If blocked or at the limit, the basket waits out the hold. A full release deals 80 + 80% Attack as physical damage once. Up to two other nearby enemies flee for 0.75s.

</details>

### Maiden Ghost

Steers her host for three seconds, then drains HP while they fight back.

Assassin · Mid / Jungle · 900 base HP · [Watch](docs/showcase/v1.13.0/Maiden-Ghost.gif)

<details>
<summary>Skills and cooldowns</summary>

![Maiden Ghost skill icons and cooldowns](docs/showcase/v1.13.0/Maiden-Ghost.png)

- **Spectral Swipe** (Basic) Her sleeve deals 24 + 70% AP magic damage.
- **Resentment** (Passive) Each champion death while she is alive grants +8% AP and attack speed. Stacks survive respawn with no cap. Only six pips show.
- **Presence Behind** (Skill 1 · 11s) Blink behind the farthest eligible enemy champion for 60 + 55% AP magic damage and 1s of Fear.
- **Ghostly Touch** (Skill 2 · 8s) Deal 20 + 30% AP + 3% of target max HP as magic damage. The HP bonus caps at 30 against non-champions. Champion hits heal 15% of HP removed, up to 3% of her max HP.
- **Possession** (Ultimate · 20s) Attach to the highest-Attack enemy in range for up to 10s. Steer for 3s, then the host can act again. A warning can send one teammate fleeing for 1s. Drain 1% of host max HP each second as magic damage. One spectral hit can deal 50% of host Attack as physical damage to a teammate. Each stack adds 8% of both base amounts. A kill or assist on the host refunds 90% of the remaining cooldown.

</details>

## Compatibility

Champion text is available in English, Korean, Japanese, Simplified Chinese, Traditional Chinese, French, Russian and Vietnamese. Voice lines are in English.

In MOBA matches, if Librarian dies while her cart is moving, the impact can lose its damage even though the stun and scattered books remain. Multiplayer and saved replays are unverified.

## Credits

Mod by [Bl0rryFac3](https://github.com/Bl0rryFac3). Thanks to the Teamfight Manager community for sharing their champion ideas, including [Archmage and Gravity Mage](https://gall.dcinside.com/mgallery/board/view/?id=teamfightmanager&no=22300) and [Golem](https://gall.dcinside.com/mgallery/board/view/?id=teamfightmanager&no=22329) by 팀갤러, and [Biker](https://m.dcinside.com/board/teamfightmanager/22333) by 삼양동거봉.

[Build instructions](BUILD.md) · [Report a bug](https://github.com/Bl0rryFac3/original_tfm2_heroes/issues)
