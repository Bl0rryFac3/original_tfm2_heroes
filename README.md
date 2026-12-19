# Original TFM2 Heroes

**v1.8.0** · Teamfight Manager 2 **0.8.0** · Windows x64 · by **Bl0rryFac3**

Seven champions for the draft. The newest is **Librarian**, a melee fighter who puts a bookshelf across an escape route. Walk into it and get rooted. Break it from too close and the books hit back.

**[Download the Windows ZIP](https://github.com/Bl0rryFac3/original_tfm2_heroes/releases/download/v1.8.0/original_tfm2_heroes_v1.8.0.zip)** · [Release notes](https://github.com/Bl0rryFac3/original_tfm2_heroes/releases/tag/v1.8.0) · [Full roster guide](docs/showcase/v1.8.0/Original-TFM2-Heroes-Collection.png)

![The seven champions, from Maiden Ghost’s tether to Librarian’s runaway cart](docs/showcase/v1.8.0/Original-TFM2-Heroes-Collection.gif)

## Who to draft

| Champion | Role | Suggested position | What to watch | Guides |
| --- | --- | --- | --- | --- |
| **Librarian** | Melee AP fighter | Jungle / Top | Roots enemies at a shelf and sends a cart down narrow jungle paths. | [PNG](docs/showcase/v1.8.0/Librarian-Showcase.png) · [GIF](docs/showcase/v1.8.0/Librarian-Showcase.gif) |
| **Blood Knight** | Melee fighter | Top / Jungle | Swings faster at low HP and reels a champion into sword range. | [PNG](docs/showcase/v1.8.0/Blood-Knight-Showcase.png) · [GIF](docs/showcase/v1.8.0/Blood-Knight-Showcase.gif) |
| **Soul Escort** | Magic assassin | Mid / Jungle | Blinks through a wounded target and pulls them back if his chain holds. | [PNG](docs/showcase/v1.8.0/Soul-Escort-Showcase.png) · [GIF](docs/showcase/v1.8.0/Soul-Escort-Showcase.gif) |
| **Ace** | Ranged carry | Bottom | Builds permanent Attack with takedowns and splits a pitch three ways. | [PNG](docs/showcase/v1.8.0/Ace-Showcase.png) · [GIF](docs/showcase/v1.8.0/Ace-Showcase.gif) |
| **Brewmaster** | Melee support | Support | Heals a teammate and raises a toast that lowers enemy defenses. | [PNG](docs/showcase/v1.8.0/Brewmaster-Showcase.png) · [GIF](docs/showcase/v1.8.0/Brewmaster-Showcase.gif) |
| **Sack Man** | Tank | Top / Support | Pulls a slowed enemy closer and carries one champion out of the fight. | [PNG](docs/showcase/v1.8.0/Sack-Man-Showcase.png) · [GIF](docs/showcase/v1.8.0/Sack-Man-Showcase.gif) |
| **Maiden Ghost** | Magic assassin | Mid / Jungle | Steers a host for 3s and keeps draining HP as the host fights. | [PNG](docs/showcase/v1.8.0/Maiden-Ghost-Showcase.png) · [GIF](docs/showcase/v1.8.0/Maiden-Ghost-Showcase.gif) |

## Install on Windows

1. Close Teamfight Manager 2. Move any old copy of `original_tfm2_heroes` outside the game’s `mods` folder.
2. Download [`original_tfm2_heroes_v1.8.0.zip`](https://github.com/Bl0rryFac3/original_tfm2_heroes/releases/download/v1.8.0/original_tfm2_heroes_v1.8.0.zip) from the release assets. The archive already contains the mod folder.
3. Extract it directly into `mods`. Check that there is just one `original_tfm2_heroes` folder between `mods` and `mod.mod_info`. Keep all the other files together.

```text
mods/
  original_tfm2_heroes/
    mod.mod_info
    original_tfm2_heroes.dll
    [required runtime assets]
```

4. Launch the game and enable **Original TFM2 Heroes** in **Mods**. Restart, then check for version **1.8.0** by **Bl0rryFac3** and seven champions in the draft.

## Champion guides

Cooldowns are in seconds before reductions. AP means Ability Power. AD means Attack. Damage values are before defenses. Select a guide to see the skill icons and full numbers.

### Librarian

A shelf behind the enemy can buy time for a cart to reach the next corner. Her finger to her lips is an idle gesture with no combat effect.

[Watch Librarian’s showcase](docs/showcase/v1.8.0/Librarian-Showcase.gif) · **Melee AP fighter** · Jungle / Top · 1,000 base HP

<details>
<summary>Open the Librarian guide and ability list</summary>

![Librarian guide with skill icons, cooldowns and Runaway Book Cart](docs/showcase/v1.8.0/Librarian-Showcase.png)

- **Book Swipe** (Basic) A heavy book deals 85% Attack + 50% AP as magic damage. Her base attack interval is 1s.
- **Book Slam** (Skill 1 · 5s) Strike one enemy for 90 + 80% AP magic damage and stun for 0.75s. Works on jungle camps.
- **Bookshelf** (Skill 2 · 11s) Place a shelf behind a champion for 4s. It has 260 + 60% AP health. Each enemy champion is rooted for 0.6s on first contact. They can walk through afterward. Destruction deals 70 + 60% AP magic damage nearby. Natural expiry is harmless.
- **Runaway Book Cart** (Ultimate · 45s) Travel up to 96 units. The first wall or enemy champion triggers 125 + 75% AP magic damage nearby. Only a direct champion hit adds 75 + 45% AP and a 1.25s stun. Scattered books slow enemies on them by 30% for up to 3s. Leaving ends the slow. Returning reapplies it for the time left. A clean miss leaves no books.

</details>

### Blood Knight

At half health his sword moves faster. Watch his HP as the blade sweeps through several enemies. The more he recovers, the more that extra speed falls away.

[Watch Blood Knight’s showcase](docs/showcase/v1.8.0/Blood-Knight-Showcase.gif) · **Melee fighter** · Top / Jungle · 975 base HP

<details>
<summary>Open the Blood Knight guide and ability list</summary>

![Blood Knight guide with skill icons, cooldowns and Blood Frenzy](docs/showcase/v1.8.0/Blood-Knight-Showcase.png)

- **Greatsword Strike** (Basic) Deal 100% Attack as physical damage. Gain 22 Attack per level, reaching 342 at level 12 before bonuses.
- **Bloodthirst** (Passive) Each 1% missing HP grants 0.5% attack speed and 0.25 percentage points of Life Steal. Round each total down. At half HP that gives 25% speed and 12 points of Life Steal. Healing reduces both bonuses.
- **Blood Sword** (Skill 1 · 6s) Sweep a 120° arc for 60 + 110% Attack as physical damage. Heal for 20% of HP removed from champions and 10% from minions and regular monsters. Shield damage gives no healing.
- **Blood Chain** (Skill 2 · 10s) Deal 40 + 50% Attack as physical damage to a champion. Pull them up to 36 units toward him, then stun for 1s.
- **Blood Frenzy** (Ultimate · 60s) For 8s, gain 25% Attack, 30% attack speed and 15 percentage points of Life Steal. This stacks with Bloodthirst. As he recovers, the missing-HP bonus shrinks while Frenzy keeps running.

</details>

### Soul Escort

The red seal over a wounded enemy opens a route through them. If the landing is unsafe, the lantern flashes where he stands.

[Watch Soul Escort’s showcase](docs/showcase/v1.8.0/Soul-Escort-Showcase.gif) · **Magic assassin** · Mid / Jungle · 900 base HP

<details>
<summary>Open the Soul Escort guide and ability list</summary>

![Soul Escort guide with skill icons, cooldowns and Escort to the Underworld](docs/showcase/v1.8.0/Soul-Escort-Showcase.png)

- **Brush** (Basic) A close brush stroke deals 32 + 70% AP magic damage.
- **Death Ledger** (Passive) Mark visible enemy champions below 35% HP. Direct hits add 12 + 12% AP magic damage against a mark. A marked kill or assist cuts both normal cooldowns by 1.5s, once per second.
- **Death Writ** (Skill 1 · 6s) Deal 65 + 65% AP magic damage. Champions lose 8 Magic Resistance for 3s. Up to two nearby minions or regular monsters take half base damage.
- **Soul Lantern Step** (Skill 2 · 8s) Blink through the nearest safe mark for 70 + 60% AP magic damage. If the enemy is isolated or Feared, two flame pulses at their position each deal 20 + 10% AP to up to three targets. Without a safe mark, flash in place for half base damage and a 4s cooldown. Both slow by 25% for 1s.
- **Escort to the Underworld** (Ultimate · 36s) Restrain one champion for 2s. They stay targetable but cannot move, attack or cast. A broken chain cancels the finish. If it holds, pull up to 24 units and deal 100 + 50% AP magic damage. Up to two other nearby enemy champions flee for 0.6s.

</details>

### Ace

His best angle is often the front line. A pitch that hits a tank can split toward the two champions standing behind it.

[Watch Ace’s showcase](docs/showcase/v1.8.0/Ace-Showcase.gif) · **Ranged carry** · Bottom · 900 base HP

<details>
<summary>Open the Ace guide and ability list</summary>

![Ace guide with skill icons, cooldowns and Perfect Game](docs/showcase/v1.8.0/Ace-Showcase.png)

- **Fastball** (Basic) Pitch a baseball for 100% Attack as physical damage.
- **Windup** (Passive) Every three champion kills or assists grant 3% Attack and attack speed for the rest of the match. Up to nine stacks (+27%). Progress survives death.
- **Play Ball!** (Skill 1 · 9s) For 3s, gain 15% movement speed. Basics deal an extra 24% Attack as physical damage to the primary target, excluding towers.
- **Three Up, Three Down** (Skill 2 · 15s) Heal 150 HP. For 6s, basics that hit a champion send a ball to each of up to two other champions within 30 units of the first. Each extra ball deals 133% Attack as physical damage.
- **Perfect Game** (Ultimate · 60s) For 6s, boost both normal skills and existing Windup bonuses by 33%. Slow enemies within 50 units by 18%. New Windup progress applies afterward. At nine stacks, the bonus rises from 27% to 36% during the boost. A fresh cast of Three Up, Three Down heals 200 HP. The target limit stays at three.

</details>

### Brewmaster

Beer helps a carry win a trade. The barbecue is worth watching when the other team has a hook. Both dishes go to teammates.

[Watch Brewmaster’s showcase](docs/showcase/v1.8.0/Brewmaster-Showcase.gif) · **Melee support** · Support · 1,000 base HP

<details>
<summary>Open the Brewmaster guide and ability list</summary>

![Brewmaster guide with skill icons, cooldowns and Cheers!](docs/showcase/v1.8.0/Brewmaster-Showcase.png)

- **Mug Swing** (Basic) A close-range hit deals 100% Attack as physical damage.
- **Craft Beer** (Skill 1 · 7s) Heal another allied champion for 90 + 55% AP and give them 25% attack speed for 3s. Brewmaster cannot serve himself.
- **Well-Grilled BBQ** (Skill 2 · 12s) Heal another allied champion for 110 + 65% AP. Block new pulls, grabs and knockbacks for 1.25s. Existing control stays in place.
- **Cheers!** (Ultimate · 30s) At the clink, Brewmaster and all eligible champions within 60 units gain 15% attack speed for 4s. Only enemies lose 12 Armor and 12 Magic Resistance for those 4s. Leaving the area keeps the effect. Craft Beer and Cheers! together add 40 percentage points of attack speed.

</details>

### Sack Man

Basket Rattle sets up a longer pull. Once the basket is full, keep an eye on the carrier’s feet. He can run out of room before his captive gets out.

[Watch Sack Man’s showcase](docs/showcase/v1.8.0/Sack-Man-Showcase.gif) · **Tank** · Top / Support · 1,150 base HP

<details>
<summary>Open the Sack Man guide and ability list</summary>

![Sack Man guide with skill icons, cooldowns and Into the Sack](docs/showcase/v1.8.0/Sack-Man-Showcase.png)

- **Sack Swing** (Basic) Swing the basket for 100% Attack as physical damage.
- **Crying Burden** (Passive) New hard control on a visible enemy champion within 50 units grants a stack, once per 1.5s. Each adds 5 Armor for 5s, up to three. Gains refresh the timer. While active, basics slow champions by 20% for 0.6s.
- **Basket Snatch** (Skill 1 · 8s) Deal 45 + 70% Attack as physical damage. Pull one champion up to 12 units, or 20 if already slowed or Feared.
- **Basket Rattle** (Skill 2 · 7s) Deal 55 + 80% Attack as physical damage in a cone and slow enemies by 30% for 1.25s.
- **Into the Sack** (Ultimate · 19s) Capture one enemy champion for 5s. They cannot act or be targeted. Travel up to 24 units. If blocked or at the limit, the basket waits out the hold. A full release deals 80 + 80% Attack as physical damage once. Up to two other nearby enemies flee for 0.75s.

</details>

### Maiden Ghost

Watch the violet tether after her host starts attacking again. The drain lasts longer than the forced movement.

[Watch Maiden Ghost’s showcase](docs/showcase/v1.8.0/Maiden-Ghost-Showcase.gif) · **Magic assassin** · Mid / Jungle · 900 base HP

<details>
<summary>Open the Maiden Ghost guide and ability list</summary>

![Maiden Ghost guide with skill icons, cooldowns and Possession](docs/showcase/v1.8.0/Maiden-Ghost-Showcase.png)

- **Spectral Swipe** (Basic) Her sleeve deals 24 + 70% AP magic damage.
- **Resentment** (Passive) Each champion death while she is alive grants +8% AP and attack speed. Stacks survive respawn with no cap. Only six pips show.
- **Presence Behind** (Skill 1 · 11s) Blink behind the farthest eligible enemy champion for 60 + 55% AP magic damage and 1s of Fear.
- **Ghostly Touch** (Skill 2 · 8s) Deal 20 + 30% AP + 3% of target max HP as magic damage. The HP bonus caps at 30 against non-champions. Champion hits heal 15% of HP removed, up to 3% of her max HP.
- **Possession** (Ultimate · 20s) Attach to the highest-Attack enemy in range for up to 10s. Steer for 3s, then the host can act again. A warning can send one teammate fleeing for 1s. Drain 1% of host max HP each second as magic damage. One spectral hit can deal 50% of host Attack as physical damage to a teammate. Each stack adds 8% of both base amounts. A kill or assist on the host refunds 90% of the remaining cooldown.

</details>

## Compatibility and credits

Built for **Teamfight Manager 2 0.8.0 on Windows x64**. If Librarian dies while her cart is moving, the cart can still stun and scatter books in a MOBA match, but the game can drop the impact damage.

Champion names and skills are available in English, Korean, Japanese, Simplified Chinese, Traditional Chinese, French, Russian and Vietnamese. Spoken lines are in English.

Created by **Bl0rryFac3**. Thanks to the players who suggested champions and tested the roster.
