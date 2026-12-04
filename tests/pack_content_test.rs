use ygo_utils::packs;
use ygo_utils::packs::{CardInfo, Rarity};

// Placing tests together to reduce calls to get_all_secret_packs as it may return 5xx
#[tokio::test]
async fn get_packs_and_content() {
    let packs = packs::get_all_secret_packs()
        .await
        .expect("Failed to get all packs");

    // Pack with no content added or removed
    let pack_name = "The Bizarre Playing Board";

    let pack = packs
        .iter()
        .filter(|p| p.name == pack_name)
        .next()
        .expect("Could not find pack");

    let cards = packs::get_pack_contents(pack)
        .await
        .expect("Failed to get pack contents")
        .cards;

    assert!(cards.contains(&CardInfo {
        name: String::from("Mamonaka the Vaylantz United"),
        rarity: Rarity::UR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));

    assert!(cards.contains(&CardInfo {
        name: String::from("Arktos XII - Chronochasm Vaylantz"),
        rarity: Rarity::UR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Performapal Pendulum Sorcerer"),
        rarity: Rarity::UR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Performapal Monkeyboard"),
        rarity: Rarity::UR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Performapal Celestial Magician"),
        rarity: Rarity::UR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Vaylantz World - Shinra Bansho"),
        rarity: Rarity::UR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Vaylantz World - Konig Wissen"),
        rarity: Rarity::UR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Vaylantz Genesis Grand Duke"),
        rarity: Rarity::SR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Performapal Skullcrobat Joker"),
        rarity: Rarity::SR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Performapal Odd-Eyes Valet"),
        rarity: Rarity::SR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Performapal Barokuriboh"),
        rarity: Rarity::SR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Performapal Classikuriboh"),
        rarity: Rarity::SR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Performapal Gentrude"),
        rarity: Rarity::SR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Performapal Ladyange"),
        rarity: Rarity::SR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Performapal Duelist Extraordinaire"),
        rarity: Rarity::SR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Shinonome the Vaylantz Priestess"),
        rarity: Rarity::SR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Performapal Dramatic Theater"),
        rarity: Rarity::SR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Vaylantz Wakening - Solo Activation"),
        rarity: Rarity::SR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Performapal Silver Claw"),
        rarity: Rarity::R,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Performapal Trampolynx"),
        rarity: Rarity::R,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Performapal Parrotrio"),
        rarity: Rarity::R,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Performapal Gold Fang"),
        rarity: Rarity::R,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Performapal Laugh Maker"),
        rarity: Rarity::R,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Performapal Smile Sorcerer"),
        rarity: Rarity::R,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Performapal Odd-Eyes Butler"),
        rarity: Rarity::R,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Nazuki the Vaylantz Ninja"),
        rarity: Rarity::R,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Vaylantz Buster Baron"),
        rarity: Rarity::R,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Dueltaining"),
        rarity: Rarity::R,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Vaylantz Wars - The Place of Beginning"),
        rarity: Rarity::R,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Saion the Vaylantz Archer"),
        rarity: Rarity::N,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Hojo the Vaylantz Warrior"),
        rarity: Rarity::N,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Vaylantz Voltage Viscount"),
        rarity: Rarity::N,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Vaylantz Mad Marquess"),
        rarity: Rarity::N,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Vaylantz Dominator Duke"),
        rarity: Rarity::N,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Performapal Odd-Eyes Seer"),
        rarity: Rarity::N,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Smile World"),
        rarity: Rarity::N,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Smile Universe"),
        rarity: Rarity::N,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Smile Action"),
        rarity: Rarity::N,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Smile Potion"),
        rarity: Rarity::N,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Performapal Pinch Helper"),
        rarity: Rarity::N,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));

    // Pack with content added and removed
    let pack_name = "New Frontier";

    let pack = packs
        .iter()
        .filter(|p| p.name == pack_name)
        .next()
        .expect("Could not find pack");

    let cards = packs::get_pack_contents(pack)
        .await
        .expect("Failed to get pack contents")
        .cards;

    // assert!(cards.contains(&CardInfo {
    //     name: String::from("Blazing Cartesia, the Virtuous"),
    //     rarity: Rarity::UR,
    //     pack_name: String::from(pack_name),
    //     // removed_on: Some(chrono::NaiveDate::from_ymd_opt(2026, 6, 4).unwrap()),
    //     // added_on: None
    // }));
    // assert!(cards.contains(&CardInfo {
    //     name: String::from("Aluber the Jester of Despia"),
    //     rarity: Rarity::SR,
    //     pack_name: String::from(pack_name),
    //     // removed_on: Some(chrono::NaiveDate::from_ymd_opt(2026, 6, 4).unwrap()),
    //     // added_on: None
    // }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Fallen of the White Dragon"),
        rarity: Rarity::UR,
        pack_name: String::from(pack_name),
        // removed_on: None,
        // added_on: Some(chrono::NaiveDate::from_ymd_opt(2026, 6, 4).unwrap())
    }));

    assert!(cards.contains(&CardInfo {
        name: String::from("Tri-Brigade Arms Bucephalus II"),
        rarity: Rarity::UR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Despian Luluwalilith"),
        rarity: Rarity::UR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Rindbrumm the Striking Dragon"),
        rarity: Rarity::UR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Albion the Sanctifire Dragon"),
        rarity: Rarity::UR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Guiding Quem, the Virtuous"),
        rarity: Rarity::UR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Tri-Brigade Ferrijit the Barren Blossom"),
        rarity: Rarity::SR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Tri-Brigade Bearbrumm the Rampant Rampager"),
        rarity: Rarity::SR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Fallen of Albaz"),
        rarity: Rarity::SR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Incredible Ecclesia, the Virtuous"),
        rarity: Rarity::SR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("The Golden Swordsoul"),
        rarity: Rarity::SR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Icejade Creation Aegirocassis"),
        rarity: Rarity::SR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("The Abyss Dragon Swordsoul"),
        rarity: Rarity::SR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("The Bystial Aluber"),
        rarity: Rarity::SR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Icejade Ran Aegirine"),
        rarity: Rarity::SR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Icejade Manifestation"),
        rarity: Rarity::SR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Tri-Brigade Roar"),
        rarity: Rarity::SR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("New Frontier"),
        rarity: Rarity::SR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Brightest, Blazing, Branded King"),
        rarity: Rarity::SR,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Tri-Brigade Rugal the Silver Sheller"),
        rarity: Rarity::R,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Tri-Brigade Fraktall"),
        rarity: Rarity::R,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Icejade Tremora"),
        rarity: Rarity::R,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Springans Kitt"),
        rarity: Rarity::R,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Decisive Battle of Golgonda"),
        rarity: Rarity::R,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Tri-Brigade Showdown"),
        rarity: Rarity::R,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Light of the Branded"),
        rarity: Rarity::R,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Million-Century Ice Prison"),
        rarity: Rarity::R,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Icejade Erosion"),
        rarity: Rarity::R,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Etude of the Branded"),
        rarity: Rarity::R,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Tri-Brigade Nervall"),
        rarity: Rarity::N,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Tri-Brigade Kerass"),
        rarity: Rarity::N,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Despian Tragedy"),
        rarity: Rarity::N,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Icejade Acti"),
        rarity: Rarity::N,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Icejade Tinola"),
        rarity: Rarity::N,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Fallen of Argyros"),
        rarity: Rarity::N,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Spright Gamma Burst"),
        rarity: Rarity::N,
        pack_name: String::from(pack_name),
        //  removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Swordsoul Punishment"),
        rarity: Rarity::N,
        pack_name: String::from(pack_name),
        // removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Blink Out"),
        rarity: Rarity::N,
        pack_name: String::from(pack_name),
        // removed_on: None,
        // added_on: None
    }));
    assert!(cards.contains(&CardInfo {
        name: String::from("Gigantic Thundercross"),
        rarity: Rarity::N,
        pack_name: String::from(pack_name),
        // removed_on: None,
        // added_on: None
    }));
}
