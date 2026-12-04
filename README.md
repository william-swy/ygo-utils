# Description
A collection of utilties for Master Duel

- [**Banlist generator**](#banlist-generator) - Generator Master Duel banlist for EDOPro simulator
- [**SR crafting**](#sr-crafting) - Determines which SRs to craft to unlock secret packs to open

## Banlist Generator

One may want to build a deck in EDOPro with a specific MasterDuel banlist in effect.

Generates a banlist file that is compatible with the EDOPro simulator.



### CLI Options
```
Usage: banlist.exe [OPTIONS] <--show <SHOW>|--generate <GENERATE>>

Options:
  -s, --show <SHOW>              [possible values: all, current, next]
  -g, --generate <GENERATE>      
  -d, --debug                    
  -o, --output-dir <OUTPUT_DIR>  
  -h, --help                     Print help
  -V, --version                  Print version
```

`show` will show all available Master Duel banlists.
They are named by their effective date in YYYY-MM-DD format. These dates can be passed as an argument for `generate`.

`generate` will generate the conf file for the specified banlist. Banlists are specified by the effective date in YYYY-MM-DD format. This will generate a file
with the name `<YYYY-MM-DD>_master_duel.lflist.conf`. Place this file under `<EDOPro install location>/repositories/lflists`.

### Output File Snippet
```
#[2026-09-03 Master Duel]
!2026-09-03 Master Duel
#Forbidden
35059553 0 --Kaiser Colosseum
78706415 0 --Fiber Jar
88581108 0 --True King of All Calamities
8903700 0 --Djinn Releaser of Rituals
59750328 0 --Card of Demise
88071625 0 --The Tyrant Neptune
76815942 0 --Lyrilusc - Independent Nightingale
58921041 0 --Anti-Spell Fragrance
28566710 0 --Last Turn
43262273 0 --Appointer of the Red Lotus
87639778 0 --Harpie's Feather Storm
... more omitted for brevity
```

## SR Crafting
On crafting a SR or UR, the respective secret pack(s) that the card is part of will be unlocked for a period of time. The first time such pack is unlocked, one free pull is obtained. Crafting SRs is a way to obtain free pack pulls.

### "Which SRs should one craft to obtain all the free pulls?"

This utility gives a list of SRs to craft listed in highest value (unlocks most pulls) first by taking in a list of secret packs that are already unlocked.

For example, given an input file `packs.text`
```
Fallen Dragon's Starmancery
Legend of the Blue Eyes
The Azure in the Ivory
Radiant Stone Dragon
Alba Abyss
Guardian of the Sacred Summit
```

Running 
```
./crafting -p packs.text
```

results in the following output. The packs unlocked are shown beside he associated card. Cards that only unlock less than three packs are omitted for brevity. Once a card has been crafted, `packs.text` can be updated with the newly unlocked packs. This tool can be run again to get an updated list.
```
SR cards to craft:
Angel Statue - Azurune -- [Magnificence of Angels, Infernal Labyrinth of No Escape, Team Solar System on the Rise!, Fires of Infinity]
Armory Call -- [Guided by Fate, Awakening of the Ancients, Destruction Patron Thunderclap Empire, A Dance Dedicated to the Heavens]
Fallen of Albaz -- [The Hotheads of the Great Sand Sea, New Frontier, Echo Chamber Nation, The Iron Alliance Sworn in Blue]
Full Armored Black Ray Lancer -- [Shark's Pride, Raging God of the Sea, Transmigration Reactor, Overlay of Obsidian Armor]
Kahyoreigetsu -- [Creation Patron Divine Art Campus, Moonlit Avian Dance, Legends of Old, Seekers of Witchcraft]
PSY-Framegear Gamma -- [Cycle of Life and Death, The Ultimate Traditional Art, Space-Time Transcendents, Dawn of the Psychics]
Allure of Darkness -- [Evil Cyber Agent, Invader of the Ashened Ruins, The Infinite Void]
Archfiend's Ghastly Glitch -- [Roused from Destruction, The Trap in the Wicked Castle, Shadow of an Eternal Vow]
Courageous Crimson Chevalier Bradamante -- [Blazing Vitality, The Noble Knights of Crimson Flowers, Guided by the Noble Blade]
Dark Armed Dragon -- [Dragons of Origin and Calamity, Monster Overdrive, Dragon Luster]
Egyptian God Slime -- [Crystal Realm Defier, The Ones Who Serve Ra, The Great Olds]
Final Bringer of the End Times -- [Thunderous Storm Personified, Natural Selection, Dragon Lord of Three Realms]
Hieratic Sky Dragon Overlord of Heliopolis -- [Gods of Abyss and Arcadia, Dragon Kings from the Abyss, Space-Time Vortex]
Ipiria -- [Burst of Zapping Energy!, Sacred Imperial Tomb, Curse of the Serpent]
Like the Diabell -- [Atonement's End, Fruits of the Sinful, Sinful Serpent's Stare]
Marshalling Field -- [Altered Heraldry, Timeworn Legacies, Colossal Mech]
Number 11: Big Eye -- [The Invisible Hand Delivers Salvation, A Warrior of Seething Anger, Number Recall]
Performapal Skullcrobat Joker -- [Draconic Resplendence, Captivating Curtain Call, The Bizarre Playing Board]
Pre-Preparation of Rites -- [Evil-Banishing Mythical Gods, Fires of Scorching Bonds, Miraculous Advent]
Seraphim Papillion -- [Insect Metamorphosis, Beetle Troops Roll Out, Flowers That Thrive Upon Woe]
Sky Striker Mecha - Hornet Drones -- [Sky Striker Awakening, Singular Strike Overthrow, Tasty Treat Team]
Spellbook of Knowledge -- [Mastery of the Grimoire, Electron Illusions, Great Propheseers]
... more omitted for brevity
```

### "I only know the SRs I crafted prior, what should the input file be for above?"

Given an input file of crafted SRs `cards.text`
```
Fallen of Albaz
Number 11: Big Eye
Egyptian God Slime
```
Running
```
crafting -c cards_crafted.text
```

Results in
```
Packs already unlocked:
The Iron Alliance Sworn in Blue
Number Recall
Echo Chamber Nation
Crystal Realm Defier
The Great Olds
A Warrior of Seething Anger
New Frontier
The Hotheads of the Great Sand Sea
The Invisible Hand Delivers Salvation
The Ones Who Serve Ra
```

These pack names can be copied to a file and inputted to this tool to get all the SRs to craft.

**Note**: Master Duel sometimes will update a pack. For example, a SR can be removed from a pack and later added to a new pack. Or a SR can become forbidden. Thus, determining which packs have been unlocked may have a margin of error. For example, if a SR was crafted before it was removed from a pack, running this tool after the card was removed from the pack will not list the pack as previously unlocked even though it was previously unlocked.

### CLI Options
```
crafting.exe [OPTIONS] <--cards-generated [<CARDS_GENERATED>]|--packs-unlocked [<PACKS_UNLOCKED>]>

Options:
  -c, --cards-generated [<CARDS_GENERATED>]  
  -p, --packs-unlocked [<PACKS_UNLOCKED>]    
  -r, --refresh-cache                        
  -h, --help                                 Print help
  -V, --version                              Print version
```

## Building From Source
Utilities can be built using `cargo`.

```
cargo build
```