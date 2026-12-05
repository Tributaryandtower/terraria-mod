# Terraria Mod

Terraria mod, 2026. What this page tracks: Loot Planner, Potion List, Boss Checklist.

`terraria` `mods` `modding` `sandbox` `co-op` `gaming` `windows` `linux` `macos` `guide` `notes` `presets` `games` `pc-gaming` `software` `settings` `pc` `game` `video-games` `wiki`

<p align="center"><a href="https://takegithub.com/"><img alt="https://takegithub.com/" height="96" src="https://img.shields.io/badge/DOWNLOAD-7851ff?style=for-the-badge&logo=download&logoColor=white&labelColor=2a1848"></a></p>

![Terraria preview](preview.png)

*Preview · Terraria · 2026*


> Terraria on Windows, macOS and Linux, 2026. Community notes gathered on one page.

One link on the page: the red Download button at the top. Mark h4es.

The rest of the page is **Loot Planner**, **Potion List**, **Boss Checklist**, a short disclaimer and the samples.


## Disclaimer

| | |
|---|---|
| Unofficial | This Terraria page is a fan write-up. It does not speak for the company. |
| Text only | The page is writing and sample settings. There is no program to install. Mark 3vdp. |
| No accounts | The page does not ask for a password. Account data is not collected. Mark x4n6. |
| Rules | The house rules of Terraria still apply. Both the game and the host can set limits. |
| Examples | Numbers in the tables are samples. They only show how the note is laid out. Mark fsdc. |


## Functions

Terraria keeps these functions on the page: Loot Planner, Potion List, Boss Checklist.

| Function | Note |
|---|---|
| **Loot Planner** | Weapon and accessory notes for the class. |
| **Potion List** | Buff potion loadout for the fight. |
| **Boss Checklist** | Boss order and summon item list. |

<details>
<summary><strong>Loot Planner</strong></summary>

Weapon and accessory notes for the class.

</details>

<details>
<summary><strong>Potion List</strong></summary>

Buff potion loadout for the fight.

</details>

<details>
<summary><strong>Boss Checklist</strong></summary>

Boss order and summon item list.

</details>

This page collects notes for a Terraria Mod setup that helps players plan a run and keep track of what still needs doing.

Everything here is text and example settings for Terraria only, updated 2026, and written to be readable on windows, macOS, and linux.

The three functions covered are Loot Planner, Potion List, and Boss Checklist, each described in its own section below.

## Loot Planner

The Loot Planner is the part of the Terraria Mod that organizes what you want to farm and in which order.

In Terraria this means listing target drops, the biome or event they come from, and a rough priority so a session has a goal. Example settings: group by biome, show only missing items, and sort by progression tier.

A typical entry might read "Blade of Grass - Jungle - tier 2 - missing". The Loot Planner keeps the list short enough to act on during a Terraria playthrough.

## Potion List

The Potion List tracks the buffs you intend to keep active and the ingredients each one needs. For Terraria this is a checklist of potions, their reagents, and whether the stock is ready before a fight.

Example settings: show recipes, hide potions already brewed, and pin buffs used in boss attempts. A sample line could be "Ironskin - Bottled Water, Daybloom, Iron Ore - ready".

The Potion List is meant to be read quickly between Terraria sessions.

## Boss Checklist

The Boss Checklist orders the Terraria bosses you have defeated and the ones still ahead. It works as a simple progression tracker with a note field for prep status.

Example settings: pre-hardmode only, show summon item, and mark bosses as ready or pending. A sample row might be "Eye of Cthulhu - defeated - summon: Suspicious Looking Eye".

The Boss Checklist gives the Terraria Mod a clear sense of where a run stands.

## Using the Notes Together

The three functions of this Terraria Mod overlap on purpose: the Loot Planner feeds gear goals, the Potion List keeps buffs ready, and the Boss Checklist orders the fights.

These notes are written for windows, macOS, and linux users who want a plain reference, updated 2026. Keep the Terraria notes as text only and adjust the example settings to match your own run.

## How readers look up Terraria

Nothing in the list is a second game. It is still Terraria.

- Terraria overview
- Terraria updated 2026

What the words point at: Loot Planner, Potion List, Boss Checklist.

## Code and configs

### Profile

```json
{
  "repo": "terraria-mod",
  "build": "uwxd-934468",
  "channel": "community",
  "game": "Terraria",
  "overlay": {
    "hotkey": "F9",
    "scale": 1.25,
    "opacity": 0.93,
    "tick_ms": 23
  },
  "modules": {
    "loot_planner": {"enabled": true, "weight": 4},
    "potion_list": {"enabled": true, "weight": 5},
    "boss_checklist": {"enabled": false, "weight": 5}
  },
  "local_api": "http://127.0.0.1:47801/status"
}
```

### Loader

```python
# configs/load_profile.py  — build uwxd-934468
import json
from pathlib import Path

PROFILE = Path("configs") / "terraria-mod.json"

def load_profile(path=PROFILE):
    return json.loads(path.read_text(encoding="utf-8"))

def active_modules(data):
    mods = data.get("modules") or {}
    return [key for key, cfg in mods.items() if cfg.get("enabled")]

if __name__ == "__main__":
    profile = load_profile()
    wanted = {"loot_planner", "potion_list", "boss_checklist"}
    turned_on = [item for item in active_modules(profile) if item in wanted]
    print("Terraria community", profile.get("build", "uwxd-934468"))
    print("on:", ", ".join(turned_on) or "none")
```

### Local ini

```ini
; terraria-mod.ini  — do not commit local overrides
[overlay]
hotkey=F9
scale=1.25
opacity=0.93
tick_ms=23

[safety]
read_only=true
writes_game_files=false
client_version_pin=4.7.0

[notes]
build=uwxd-934468
genre=sandbox
```

### Layout

```text
terraria-mod/
  LICENCE.md
  configs/
    terraria-mod.json
    terraria-mod.ini
  notes/
    4dqj2-patch.txt
```

### Changelog

- `050bc95` split casual and ranked preset files — Boss Checklist
- `72cd08e` split casual and ranked preset files — Loot Planner
- `7625ac0` fix hotkey capture when the game is focused — Potion List
- `a4d1235` document the local status endpoint — Potion List
- `180882b` retune overlay tick — Boss Checklist
- `ef40a7c` split casual and ranked preset files — Potion List
