use std::process::Command;

const BIN_PATH: &str = env!("CARGO_BIN_EXE_ygo-utils");

#[test]
fn test_help_output() {
    let output = Command::new(BIN_PATH)
        .arg("--help")
        .output()
        .expect("failed to execute binary");

    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).expect("Output has invalid utf-8 character");
    assert!(stdout.contains("-s, --show <SHOW>"));
    assert!(stdout.contains("-g, --generate <GENERATE>"));
    assert!(stdout.contains("-d, --debug"));
    assert!(stdout.contains("-h, --help"));
    assert!(stdout.contains("-V, --version"));
}

#[test]
fn test_generate_output() {
    let bin_dir = std::path::Path::new(BIN_PATH).parent().expect("binary parent directory not found");

    let output = Command::new(BIN_PATH)
        .arg("--generate")
        .arg("2026-09-03")
        .arg("--output-dir")
        .arg(bin_dir)
        .output()
        .expect("failed to execute binary");

    println!("{:#?}", output.status);
    println!("{:#?}", String::from_utf8(output.stdout).unwrap());
    println!("{:#?}", String::from_utf8(output.stderr).unwrap());

    assert!(output.status.success());

    let banlist_path = bin_dir.join("2026-09-03_master_duel.lflist.conf");

    let contents = std::fs::read_to_string(banlist_path).expect("Failed to read banlist file");

    assert!(contents.contains("0 --Fiber Jar"));
    assert!(contents.contains("0 --Naturia Rosewhip"));
    assert!(contents.contains("0 --Artifact Scythe"));
    assert!(contents.contains("0 --Self-Destruct Button"));
    assert!(contents.contains("0 --Confiscation"));
    assert!(contents.contains("0 --Anti-Spell Fragrance"));
    assert!(contents.contains("0 --Secret Village of the Spellcasters"));
    assert!(contents.contains("0 --Archlord Kristya"));
    assert!(contents.contains("0 --Cold Wave"));
    assert!(contents.contains("0 --True King of All Calamities"));
    assert!(contents.contains("0 --Called by the Grave"));
    assert!(contents.contains("0 --Chaos Ruler, the Chaotic Magical Dragon"));
    assert!(contents.contains("0 --Ryzeal Cross"));
    assert!(contents.contains("0 --Vanity's Emptiness"));
    assert!(contents.contains("0 --Mind Master"));
    assert!(contents.contains("0 --Evilswarm Ouroboros"));
    assert!(contents.contains("0 --Delinquent Duo"));
    assert!(contents.contains("0 --Jowgen the Spiritualist"));
    assert!(contents.contains("0 --Dimension Fusion"));
    assert!(contents.contains("0 --The Tyrant Neptune"));
    assert!(contents.contains("0 --Last Will"));
    assert!(contents.contains("0 --Number 89: Diablosis the Mind Hacker"));
    assert!(contents.contains("0 --Fossil Dyna Pachycephalo"));
    assert!(contents.contains("0 --Cyber-Stein"));
    assert!(contents.contains("0 --Blackwing - Gofu the Vague Shadow"));
    assert!(contents.contains("0 --Summon Limit"));
    assert!(contents.contains("0 --Maliss <Q> Red Ransom"));
    assert!(contents.contains("0 --Union Carrier"));
    assert!(contents.contains("0 --Giant Trunade"));
    assert!(contents.contains("0 --Catapult Turtle"));
    assert!(contents.contains("0 --Lavalval Chain"));
    assert!(contents.contains("0 --Smoke Grenade of the Thief"));
    assert!(contents.contains("0 --Primeval Planet Perlereino"));
    assert!(contents.contains("0 --Phantasmal Lord Ultimitl Bishbaalkin"));
    assert!(contents.contains("0 --Abyss Dweller"));
    assert!(contents.contains("0 --Mirage of Nightmare"));
    assert!(contents.contains("0 --Pot of Prosperity"));
    assert!(contents.contains("0 --Imperial Order"));
    assert!(contents.contains("0 --Toon Cannon Soldier"));
    assert!(contents.contains("0 --Barrier Statue of the Stormwinds"));
    assert!(contents.contains("0 --Divine Sword - Phoenix Blade"));
    assert!(contents.contains("0 --Level Eater"));
    assert!(contents.contains("0 --Toadally Awesome"));
    assert!(contents.contains("0 --Set Rotation"));
    assert!(contents.contains("0 --Trap Dustshoot"));
    assert!(contents.contains("0 --Outer Entity Azathot"));
    assert!(contents.contains("0 --Ido the Supreme Magical Force"));
    assert!(contents.contains("0 --Kaiser Colosseum"));
    assert!(contents.contains("0 --Branded Expulsion"));
    assert!(contents.contains("0 --Guardragon Elpy"));
    assert!(contents.contains("0 --Knightmare Corruptor Iblee"));
    assert!(contents.contains("0 --Number 95: Galaxy-Eyes Dark Matter Dragon"));
    assert!(contents.contains("0 --Harpie's Feather Storm"));
    assert!(contents.contains("0 --Pot of Greed"));
    assert!(contents.contains("0 --Superheavy Samurai Soulbreaker Armor"));
    assert!(contents.contains("0 --The Forceful Sentry"));
    assert!(contents.contains("0 --Mass Driver"));
    assert!(contents.contains("0 --Card of Safe Return"));
    assert!(contents.contains("0 --Obedience Schooled"));
    assert!(contents.contains("0 --Elder Entity Norden"));
    assert!(contents.contains("0 --Topologic Gumblar Dragon"));
    assert!(contents.contains("0 --Gimmick Puppet Nightmare"));
    assert!(contents.contains("0 --Substitoad"));
    assert!(contents.contains("0 --Premature Burial"));
    assert!(contents.contains("0 --Number 41: Bagooska the Terribly Tired Tapir"));
    assert!(contents.contains("0 --Number 41: Bagooska the Terribly Tired Tapir"));
    assert!(contents.contains("0 --Barrier Statue of the Drought"));
    assert!(contents.contains("0 --Apollousa, Bow of the Goddess"));
    assert!(contents.contains("0 --Apollousa, Bow of the Goddess"));
    assert!(contents.contains("0 --Number 16: Shock Master"));
    assert!(contents.contains("0 --Tearlaments Merrli"));
    assert!(contents.contains("0 --Dandylion"));
    assert!(contents.contains("0 --Magical Explosion"));
    assert!(contents.contains("0 --Tempest Magician"));
    assert!(contents.contains("0 --Soul Charge"));
    assert!(contents.contains("0 --Fishborg Blaster"));
    assert!(contents.contains("0 --Hot Red Dragon Archfiend King Calamity"));
    assert!(contents.contains("0 --Linkross"));
    assert!(contents.contains("0 --Artifact Mjollnir"));
    assert!(contents.contains("0 --Amazoness Archer"));
    assert!(contents.contains("0 --Number S0: Utopic ZEXAL"));
    assert!(contents.contains("0 --Kelbek the Ancient Vanguard"));
    assert!(contents.contains("0 --Terraforming"));
    assert!(contents.contains("0 --Cannon Soldier"));
    assert!(contents.contains("0 --Beatrice, Lady of the Eternal"));
    assert!(contents.contains("0 --Appointer of the Red Lotus"));
    assert!(contents.contains("0 --Performapal Five-Rainbow Magician"));
    assert!(contents.contains("0 --Graceful Charity"));
    assert!(contents.contains("0 --Phoenixian Cluster Amaryllis"));
    assert!(contents.contains("0 --Crystron Halqifibrax"));
    assert!(contents.contains("0 --Return from the Different Dimension"));
    assert!(contents.contains("0 --Butterfly Dagger - Elma"));
    assert!(contents.contains("0 --Last Turn"));
    assert!(contents.contains("0 --Card of Demise"));
    assert!(contents.contains("0 --Painful Choice"));
    assert!(contents.contains("0 --Agido the Ancient Sentinel"));
    assert!(contents.contains("0 --Royal Oppression"));
    assert!(contents.contains("0 --Magical Scientist"));
    assert!(contents.contains("0 --Cannon Soldier MK-2"));
    assert!(contents.contains("0 --Number 67: Pair-a-Dice Smasher"));
    assert!(contents.contains("0 --Wind-Up Hunter"));
    assert!(contents.contains("0 --Djinn Releaser of Rituals"));
    assert!(contents.contains("0 --Lyrilusc - Independent Nightingale"));
    assert!(contents.contains("0 --Grinder Golem"));
    assert!(contents.contains("0 --Number 86: Heroic Champion - Rhongomyniad"));
    assert!(contents.contains("0 --Life Equalizer"));
    assert!(contents.contains("0 --Mystic Mine"));
    assert!(contents.contains("0 --Sixth Sense"));
    assert!(contents.contains("0 --Guardragon Agarpain"));
    assert!(contents.contains("0 --Ultimate Offering"));
    assert!(contents.contains("0 --Ultimate Offering"));
    assert!(contents.contains("1 --Snake-Eye Ash"));
    assert!(contents.contains("1 --Card Destruction"));
    assert!(contents.contains("1 --One for One"));
    assert!(contents.contains("1 --One Day of Peace"));
    assert!(contents.contains("1 --Right Arm of the Forbidden One"));
    assert!(contents.contains("1 --Harpie's Feather Duster"));
    assert!(contents.contains("1 --Harpie's Feather Duster"));
    assert!(contents.contains("1 --Instant Fusion"));
    assert!(contents.contains("1 --Tenpai Dragon Chundra"));
    assert!(contents.contains("1 --Sangen Kaimen"));
    assert!(contents.contains("1 --Stake your Soul!"));
    assert!(contents.contains("1 --PSY-Framegear Gamma"));
    assert!(contents.contains("1 --Mitsurugi Prayers"));
    assert!(contents.contains("1 --Foolish Burial"));
    assert!(contents.contains("1 --Foolish Burial"));
    assert!(contents.contains("1 --Herald of the Arc Light"));
    assert!(contents.contains("1 --That Grass Looks Greener"));
    assert!(contents.contains("1 --Floowandereeze and the Magnificent Map"));
    assert!(contents.contains("1 --Bonfire"));
    assert!(contents.contains("1 --Bystial Magnamhut"));
    assert!(contents.contains("1 --Right Leg of the Forbidden One"));
    assert!(contents.contains("1 --Tearlaments Sulliek"));
    assert!(contents.contains("1 --Mudora the Sword Oracle"));
    assert!(contents.contains("1 --Synchro Zone"));
    assert!(contents.contains("1 --Heavy Storm"));
    assert!(contents.contains("1 --Dimension Shifter"));
    assert!(contents.contains("1 --Tearlaments Kitkallos"));
    assert!(contents.contains("1 --Tearlaments Kashtira"));
    assert!(contents.contains("1 --Allure of Darkness"));
    assert!(contents.contains("1 --WANTED: Seeker of Sinful Spoils"));
    assert!(contents.contains("1 --Sky Striker Mecha - Hornet Drones"));
    assert!(contents.contains("1 --Rahu Dracotail"));
    assert!(contents.contains("1 --Reinforcement of the Army"));
    assert!(contents.contains("1 --Maliss <P> Dormouse"));
    assert!(contents.contains("1 --Sword Ryzeal"));
    assert!(contents.contains("1 --Exodia the Forbidden One"));
    assert!(contents.contains("1 --Crossout Designator"));
    assert!(contents.contains("1 --Cupsy☆Yummy"));
    assert!(contents.contains("1 --There Can Be Only One"));
    assert!(contents.contains("1 --Left Leg of the Forbidden One"));
    assert!(contents.contains("1 --Solemn Strike"));
    assert!(contents.contains("1 --Synchro Overtake"));
    assert!(contents.contains("1 --Ext Ryzeal"));
    assert!(contents.contains("1 --Kewl Tune Rotary"));
    assert!(contents.contains("1 --Zoodiac Broadbull"));
    assert!(contents.contains("1 --Superheavy Samurai Soulpiercer"));
    assert!(contents.contains("1 --Branded Fusion"));
    assert!(contents.contains("1 --Left Arm of the Forbidden One"));
    assert!(contents.contains(r#"1 --Maxx "C""#));
    assert!(contents.contains("1 --Herald of Orange Light"));
    assert!(contents.contains("1 --Foolish Burial Goods"));
    assert!(contents.contains("1 --Skill Drain"));
    assert!(contents.contains("1 --Sangen Summoning"));
    assert!(contents.contains("1 --PSY-Framelord Omega"));
    assert!(contents.contains("1 --Gozen Match"));
    assert!(contents.contains("1 --Rivalry of Warlords"));
    assert!(contents.contains("1 --Pot of Duality"));
    assert!(contents.contains("1 --Fairy Tail - Snow"));
    assert!(contents.contains("1 --Pot of Extravagance"));
    assert!(contents.contains("1 --Solemn Warning"));
    assert!(contents.contains("1 --Solemn Judgment"));
    assert!(contents.contains("1 --Inspector Boarder"));
    assert!(contents.contains("1 --Predaplant Verte Anaconda"));
    assert!(contents.contains("1 --Maliss <P> White Rabbit"));
    assert!(contents.contains("1 --Maliss <P> Chessy Cat"));
    assert!(contents.contains("1 --Blaze Fenix, the Burning Bombardment Bird"));
    assert!(contents.contains("1 --Dracotail Lukias"));
    assert!(contents.contains("1 --Keldo the Sacred Protector"));
    assert!(contents.contains("1 --Runick Fountain"));
    assert!(contents.contains("1 --Pressured Planet Wraitsoth"));
    assert!(contents.contains("1 --Maliss in Underground"));
    assert!(contents.contains("1 --Monster Reborn"));
    assert!(contents.contains("1 --Monster Reborn"));
    assert!(contents.contains("1 --Gold Sarcophagus"));
    assert!(contents.contains("1 --Amano-Iwato"));
    assert!(contents.contains("1 --Runick Destruction"));
    assert!(contents.contains("2 --K9-66a Jokul"));
    assert!(contents.contains("2 --Kewl Tune Cue"));
    assert!(contents.contains("2 --Zoodiac Ratpier"));
    assert!(contents.contains("2 --Red Reboot"));
    assert!(contents.contains("2 --Runick Slumber"));
    assert!(contents.contains("2 --Fiendsmith Engraver"));
    assert!(contents.contains("2 --Radiant Typhoon Chant"));
    assert!(contents.contains("2 --Kewl Tune Synchro"));
    assert!(contents.contains("2 --Ketu Dracotail"));
    assert!(contents.contains("2 --Radiant Typhoon Vision"));
    assert!(contents.contains("2 --Kewl Tune Mix"));
    assert!(contents.contains("2 --Kashtira Unicorn"));
    assert!(contents.contains("2 --Vanquish Soul Jiaolong"));
    assert!(contents.contains("2 --Ame no Habakiri no Mitsurugi"));
    assert!(contents.contains("2 --Runick Tip"));
    assert!(contents.contains("2 --Droll & Lock Bird"));
    assert!(contents.contains("2 --Droll & Lock Bird"));
    assert!(contents.contains("2 --Runick Freezing Curses"));
    assert!(contents.contains("2 --Tearlaments Scheiren"));
    assert!(contents.contains("2 --Super Polymerization"));
    assert!(contents.contains("2 --D.D. Dynamite"));
    assert!(contents.contains("2 --Treasures of the Kings"));
    assert!(contents.contains("2 --Marshmao☆Yummy"));
    assert!(contents.contains("2 --Kewl Tune Reco"));
    assert!(contents.contains("2 --Vanquish Soul Razen"));
    assert!(contents.contains("2 --Necroface"));
    assert!(contents.contains("2 --Dracotail Mululu"));
}

#[test]
fn test_show_all_output() {
    let output = Command::new(BIN_PATH)
        .arg("--show")
        .arg("all")
        .output()
        .expect("failed to execute binary");

    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).expect("Output has invalid utf-8 character");

    assert!(stdout.contains("2022-01-19"));
    assert!(stdout.contains("2022-05-09"));
    assert!(stdout.contains("2022-07-11"));
    assert!(stdout.contains("2022-08-31"));
    assert!(stdout.contains("2022-09-16"));
    assert!(stdout.contains("2022-09-30"));
    assert!(stdout.contains("2022-10-28"));
    assert!(stdout.contains("2022-12-01"));
    assert!(stdout.contains("2023-01-10"));
    assert!(stdout.contains("2023-02-06"));
    assert!(stdout.contains("2023-02-14"));
    assert!(stdout.contains("2023-03-01"));
    assert!(stdout.contains("2023-03-09"));
    assert!(stdout.contains("2023-04-10"));
    assert!(stdout.contains("2023-05-01"));
    assert!(stdout.contains("2023-05-10"));
    assert!(stdout.contains("2023-06-08"));
    assert!(stdout.contains("2023-07-01"));
    assert!(stdout.contains("2023-07-13"));
    assert!(stdout.contains("2023-08-10"));
    assert!(stdout.contains("2023-09-01"));
    assert!(stdout.contains("2023-10-10"));
    assert!(stdout.contains("2023-10-30"));
    assert!(stdout.contains("2023-11-09"));
    assert!(stdout.contains("2023-12-05"));
    assert!(stdout.contains("2024-01-10"));
    assert!(stdout.contains("2024-02-07"));
    assert!(stdout.contains("2024-03-08"));
    assert!(stdout.contains("2024-04-11"));
    assert!(stdout.contains("2024-05-01"));
    assert!(stdout.contains("2024-06-07"));
    assert!(stdout.contains("2024-07-11"));
    assert!(stdout.contains("2024-07-29"));
    assert!(stdout.contains("2024-08-08"));
    assert!(stdout.contains("2024-09-12"));
    assert!(stdout.contains("2024-10-10"));
    assert!(stdout.contains("2024-10-28"));
    assert!(stdout.contains("2024-11-01"));
    assert!(stdout.contains("2024-11-07"));
    assert!(stdout.contains("2024-12-06"));
    assert!(stdout.contains("2025-01-08"));
    assert!(stdout.contains("2025-01-09"));
    assert!(stdout.contains("2025-02-06"));
    assert!(stdout.contains("2025-03-06"));
    assert!(stdout.contains("2025-03-28"));
    assert!(stdout.contains("2025-04-10"));
    assert!(stdout.contains("2025-05-09"));
    assert!(stdout.contains("2025-06-01"));
    assert!(stdout.contains("2025-06-24"));
    assert!(stdout.contains("2025-07-04"));
    assert!(stdout.contains("2025-08-04"));
    assert!(stdout.contains("2025-09-10"));
    assert!(stdout.contains("2025-10-08"));
    assert!(stdout.contains("2025-11-07"));
    assert!(stdout.contains("2025-12-05"));
    assert!(stdout.contains("2026-01-08"));
    assert!(stdout.contains("2026-02-05"));
    assert!(stdout.contains("2026-03-01"));
    assert!(stdout.contains("2026-04-01"));
    assert!(stdout.contains("2026-05-07"));
    assert!(stdout.contains("2026-06-04"));
    assert!(stdout.contains("2026-07-01"));
    assert!(stdout.contains("2026-07-09"));
    assert!(stdout.contains("2026-07-27"));
    assert!(stdout.contains("2026-08-05"));
    assert!(stdout.contains("2026-09-03"));
    assert!(stdout.contains("2026-10-06"));
    assert!(stdout.contains("2026-11-05"));
    assert!(stdout.contains("2026-11-24"));
    assert!(stdout.contains("2026-12-04"));
}

#[test]
fn test_show_current_output() {
    let output = Command::new(BIN_PATH)
        .arg("--show")
        .arg("current")
        .output()
        .expect("failed to execute binary");

    assert!(output.status.success());
}

#[test]
fn test_show_next_output() {
    let output = Command::new(BIN_PATH)
        .arg("--show")
        .arg("next")
        .output()
        .expect("failed to execute binary");

    assert!(output.status.success());
}