use crate::packs::{self, Rarity};

use std::collections::{HashMap, HashSet};

pub struct CraftedCard {
    pub name: String,
    pub rarity: packs::Rarity,
    // pub crafted_time: chrono::NaiveDate,
}

#[derive(Debug, PartialEq)]
pub struct CardToCraft {
    pub card_name: String,
    pub rarity: packs::Rarity,
    pub newly_unlocked_packs: HashSet<String>,
}

// Assume
// All contents in packs_known_gen are valid names. They are contained in `pack_info`. Each item is unique
// All contents in sr_ur_known_crafted are valid. The card field can be found in `pack_info`. Each item is unique. Card name may not be unique as a card can both be SR or UR
// If two cards acheive the same, the card that comes first alphabetically will be selected
// Returns a tuple. First element list of cards to craft. Second element list of packs already generated
pub fn sr_to_craft(
    packs_known_gen: Vec<String>,
    sr_ur_known_crafted: Vec<CraftedCard>,
    pack_info: HashMap<String, packs::PackContents>,
) -> (Vec<CardToCraft>, Vec<String>) {
    // Remove packs already known to be generated
    let valid_packs = pack_info
        .keys()
        .filter(|key| !packs_known_gen.contains(key));

    let mut packs_generated = packs_known_gen
        .iter()
        .map(String::from)
        .collect::<HashSet<String>>();

    // Remove packs that would have been generated with the specified crafted cards
    let valid_packs = valid_packs
        .filter(|pack_name| {
            for card in sr_ur_known_crafted.iter() {
                let pack_contents = &pack_info
                    .get(*pack_name)
                    .expect(&format!("Pack {} not found", pack_name))
                    .cards;

                let did_card_generate_pack = pack_contents
                    .into_iter()
                    .filter(|c| c.name == card.name && c.rarity == card.rarity)
                    // .filter(|c| c.added_on.map_or_else(|| true, |d| d > card.crafted_time))
                    // .filter(|c| c.removed_on.map_or_else(|| true, |d| d < card.crafted_time ))
                    .next()
                    .is_some();

                if did_card_generate_pack {
                    packs_generated.insert(String::from(*pack_name));
                    return false;
                }
            }
            true
        })
        .map(String::from)
        .collect::<HashSet<String>>();

    let srs = srs_to_craft_blind_greedy(valid_packs, &pack_info);

    // let mut sr_freq = HashMap::<String, i32>::new();
    // for pack_name in valid_packs {
    //     let sr_list = pack_info
    //         .get(pack_name)
    //         .expect(&format!("Pack  {} not found", pack_name))
    //         .cards
    //         .iter()
    //         .filter(|c| c.rarity == Rarity::SR);

    //     for sr in sr_list {
    //         if let Some(val) = sr_freq.get_mut(&sr.name) {
    //             *val += 1;
    //         } else {
    //             sr_freq.insert(String::from(&sr.name), 1);
    //         }
    //     }
    // }

    (srs, packs_generated.into_iter().collect())
}

// if empty
//      return empty list
// else
//      for card in unique cards from all sets
//          remaining_packs = all sets that do not include card
//          fn(remaining_packs)
//

// fn srs_to_craft(remaining_packs) {

// }

// Picks a card that generates the most num of packs for the specific generate
fn srs_to_craft_blind_greedy(
    mut packs: HashSet<String>,
    pack_info: &HashMap<String, packs::PackContents>,
) -> Vec<CardToCraft> {
    let mut sr_list = Vec::<CardToCraft>::new();
    while !packs.is_empty() {
        let sr_to_pack = sr_cards_to_packs(&packs, pack_info);

        let best_card =
            card_with_most_packs(&sr_to_pack).expect("Could not find card with most packs");

        let associated_packs = sr_to_pack.get(best_card).expect("Could not find card");

        for pack in associated_packs {
            packs.remove(pack);
        }
        sr_list.push(CardToCraft {
            card_name: String::from(best_card),
            rarity: Rarity::SR,
            newly_unlocked_packs: associated_packs.into_iter().map(String::from).collect(),
        });
    }

    sr_list
}

// Given a collection of packs returns a map of sr cards to the associated given packs
fn sr_cards_to_packs(
    packs: &HashSet<String>,
    pack_info: &HashMap<String, packs::PackContents>,
) -> HashMap<String, Vec<String>> {
    let mut cards_to_pack = HashMap::<String, Vec<String>>::new();

    for pack in packs {
        let sr_cards = pack_info
            .get(pack)
            .expect(&format!("Could not find pack {}", pack))
            .cards
            .iter()
            .filter(|s| s.rarity == Rarity::SR);

        for card in sr_cards {
            if let Some(associated_packs) = cards_to_pack.get_mut(&card.name) {
                if !associated_packs.contains(&pack) {
                    associated_packs.push(String::from(pack));
                }
            } else {
                cards_to_pack.insert(
                    String::from(&card.name),
                    vec![String::from(&card.pack_name)],
                );
            }
        }
    }

    cards_to_pack
}

pub fn unlockable_packs(
    sr_cards: &Vec<CraftedCard>,
    pack_info: &HashMap<String, packs::PackContents>,
) -> HashSet<String> {
    sr_cards
        .iter()
        .flat_map(|card| {
            pack_info.iter().filter_map(|(k, v)| {
                v.cards
                    .iter()
                    .filter(|c| c.name == card.name && c.rarity == card.rarity)
                    .next()
                    .is_some()
                    .then_some(k)
            })
        })
        .map(String::from)
        .collect::<HashSet<String>>()
}

// Map should never be empty
fn card_with_most_packs(card_to_packs: &HashMap<String, Vec<String>>) -> Option<&str> {
    let mut card = None;
    let mut count = 0;

    for (card_name, packs) in card_to_packs {
        let num = packs.len();
        if num > count {
            card = Some(card_name);
            count = num
        } else if num == count {
            if card.is_none() || card.is_some_and(|c| card_name < c) {
                card = Some(card_name);
            }
        }
    }
    card.map(String::as_str)
}

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, HashSet};

    use crate::crafting::{CardToCraft, CraftedCard, sr_to_craft};
    use crate::packs::{CardInfo, PackContents, Rarity};

    const PACK_1: &str = "test_pack_1";
    const PACK_2: &str = "test_pack_2";
    const PACK_3: &str = "test_pack_3";

    fn card_1() -> CardInfo {
        CardInfo::builder()
            .name("BEYES")
            .rarity(Rarity::SR)
            .pack_name(PACK_1)
            .build()
    }

    fn card_2() -> CardInfo {
        CardInfo::builder()
            .name("MAGIA")
            .rarity(Rarity::SR)
            .pack_name(PACK_1)
            .build()
    }

    fn card_3() -> CardInfo {
        CardInfo::builder()
            .name("REYES")
            .rarity(Rarity::SR)
            .pack_name(PACK_2)
            .build()
    }

    fn card_4() -> CardInfo {
        CardInfo::builder()
            .name("BLS")
            .rarity(Rarity::SR)
            .pack_name(PACK_2)
            // .added_on(chrono::NaiveDate::from_ymd_opt(2026, 4, 1).expect("invalid date"))
            .build()
    }

    fn card_5() -> CardInfo {
        CardInfo::builder()
            .name("BEYES")
            .rarity(Rarity::SR)
            .pack_name(PACK_2)
            // .removed_on(chrono::NaiveDate::from_ymd_opt(2026, 4, 1).expect("invalid date"))
            .build()
    }

    fn card_6() -> CardInfo {
        CardInfo::builder()
            .name("DMOD")
            .rarity(Rarity::SR)
            .pack_name(PACK_3)
            .build()
    }

    fn card_7() -> CardInfo {
        CardInfo::builder()
            .name("DRAGOON")
            .rarity(Rarity::SR)
            .pack_name(PACK_3)
            .build()
    }

    fn card_8() -> CardInfo {
        CardInfo::builder()
            .name("DM")
            .rarity(Rarity::SR)
            .pack_name(PACK_2)
            .build()
    }

    fn pack_1_contents() -> PackContents {
        PackContents::from(vec![card_1(), card_2()])
    }

    fn pack_2_contents() -> PackContents {
        PackContents::from(vec![card_3(), card_4(), card_5(), card_8()])
    }

    fn pack_3_contents() -> PackContents {
        PackContents::from(vec![card_6(), card_7()])
    }

    #[test]
    fn test_single_pack_no_packs_known_gen_no_cards_crafted() {
        let pack_info = HashMap::from([(String::from(PACK_1), pack_1_contents())]);

        let (cards_to_craft, packs_already_unlocked) = sr_to_craft(vec![], vec![], pack_info);

        assert_eq!(packs_already_unlocked.len(), 0);
        assert_eq!(cards_to_craft.len(), 1);

        assert!(cards_to_craft.contains(&CardToCraft {
            card_name: String::from("BEYES"),
            rarity: Rarity::SR,
            newly_unlocked_packs: HashSet::from([String::from(PACK_1)])
        }));
    }

    #[test]
    fn test_single_pack_no_packs_known_gen_pack_sr_alrdy_crafted() {
        let pack_info = HashMap::from([(String::from(PACK_1), pack_1_contents())]);

        let (cards_to_craft, packs_already_unlocked) = sr_to_craft(
            vec![],
            vec![CraftedCard {
                name: String::from("BEYES"),
                rarity: Rarity::SR,
                // crafted_time: chrono::NaiveDate::from_ymd_opt(2026, 10, 1).expect("invalid date"),
            }],
            pack_info,
        );

        assert_eq!(cards_to_craft.len(), 0);
        assert_eq!(packs_already_unlocked.len(), 1);
        assert!(packs_already_unlocked.contains(&String::from(PACK_1)));
    }

    #[test]
    fn test_single_pack_packs_alrdy_gen_no_cards_crafted() {
        let pack_info = HashMap::from([(String::from(PACK_1), pack_1_contents())]);

        let (cards_to_craft, packs_already_unlocked) =
            sr_to_craft(vec![String::from(PACK_1)], vec![], pack_info);

        assert_eq!(cards_to_craft.len(), 0);
        assert_eq!(packs_already_unlocked.len(), 1);
        assert!(packs_already_unlocked.contains(&String::from(PACK_1)));
    }

    #[test]
    fn test_single_pack_packs_alrdy_gen_pack_sr_alrdy_crafted() {
        let pack_info = HashMap::from([(String::from(PACK_1), pack_1_contents())]);

        let (cards_to_craft, packs_already_unlocked) = sr_to_craft(
            vec![String::from(PACK_1)],
            vec![CraftedCard {
                name: String::from("BEYES"),
                rarity: Rarity::SR,
                // crafted_time: chrono::NaiveDate::from_ymd_opt(2026, 10, 1).expect("invalid date"),
            }],
            pack_info,
        );

        assert_eq!(cards_to_craft.len(), 0);
        assert_eq!(packs_already_unlocked.len(), 1);
        assert!(packs_already_unlocked.contains(&String::from(PACK_1)));
    }

    // #[test]
    // fn test_single_pack_card_crafted_before_added_date() {

    // }

    // #[test]
    // fn test_single_pack_card_crafted_after_added_date() {

    // }

    #[test]
    fn test_multiple_pack_no_pack_gen_no_cards_crafted() {
        let pack_info = HashMap::from([
            (String::from(PACK_1), pack_1_contents()),
            (String::from(PACK_2), pack_2_contents()),
            (String::from(PACK_3), pack_3_contents()),
        ]);

        let (cards_to_craft, packs_already_unlocked) = sr_to_craft(vec![], vec![], pack_info);

        assert_eq!(cards_to_craft.len(), 2);
        assert_eq!(packs_already_unlocked.len(), 0);

        assert!(cards_to_craft.contains(&CardToCraft {
            card_name: String::from("BEYES"),
            rarity: Rarity::SR,
            newly_unlocked_packs: HashSet::from([String::from(PACK_1), String::from(PACK_2)])
        }));

        assert!(cards_to_craft.contains(&CardToCraft {
            card_name: String::from("DMOD"),
            rarity: Rarity::SR,
            newly_unlocked_packs: HashSet::from([String::from(PACK_3)])
        }));
    }

    #[test]
    fn test_multiple_pack_one_pack_alrdy_gen_no_cards_crafted() {
        let pack_info = HashMap::from([
            (String::from(PACK_1), pack_1_contents()),
            (String::from(PACK_2), pack_2_contents()),
            (String::from(PACK_3), pack_3_contents()),
        ]);

        let (cards_to_craft, packs_already_unlocked) =
            sr_to_craft(vec![String::from(PACK_1)], vec![], pack_info);

        assert_eq!(cards_to_craft.len(), 2);
        assert_eq!(packs_already_unlocked.len(), 1);
        assert!(cards_to_craft.contains(&CardToCraft {
            card_name: String::from("BEYES"),
            rarity: Rarity::SR,
            newly_unlocked_packs: HashSet::from([String::from(PACK_2)])
        }));
        assert!(cards_to_craft.contains(&CardToCraft {
            card_name: String::from("DMOD"),
            rarity: Rarity::SR,
            newly_unlocked_packs: HashSet::from([String::from(PACK_3)])
        }));
    }

    #[test]
    fn test_multiple_pack_no_pack_gen_one_sr_alrdy_crafted() {
        let pack_info = HashMap::from([
            (String::from(PACK_1), pack_1_contents()),
            (String::from(PACK_2), pack_2_contents()),
            (String::from(PACK_3), pack_3_contents()),
        ]);

        let (cards_to_craft, packs_already_unlocked) = sr_to_craft(
            vec![],
            vec![CraftedCard {
                name: String::from("BEYES"),
                rarity: Rarity::SR,
            }],
            pack_info,
        );

        assert_eq!(cards_to_craft.len(), 1);
        assert_eq!(packs_already_unlocked.len(), 2);

        assert!(cards_to_craft.contains(&CardToCraft {
            card_name: String::from("DMOD"),
            rarity: Rarity::SR,
            newly_unlocked_packs: HashSet::from([String::from(PACK_3)])
        }));
    }

    #[test]
    fn test_multiple_pack_one_pack_alrdy_gen_one_sr_alrdy_crafted_same_set() {
        let pack_info = HashMap::from([
            (String::from(PACK_1), pack_1_contents()),
            (String::from(PACK_2), pack_2_contents()),
            (String::from(PACK_3), pack_3_contents()),
        ]);

        let (cards_to_craft, packs_already_unlocked) = sr_to_craft(
            vec![
                String::from(PACK_2)
            ],
            vec![CraftedCard {
                name: String::from("BLS"),
                rarity: Rarity::SR,
            }],
            pack_info,
        );

        assert_eq!(cards_to_craft.len(), 2);
        assert_eq!(packs_already_unlocked.len(), 1);

        assert!(cards_to_craft.contains(&CardToCraft {
            card_name: String::from("BEYES"),
            rarity: Rarity::SR,
            newly_unlocked_packs: HashSet::from([String::from(PACK_1)])
        }));
        assert!(cards_to_craft.contains(&CardToCraft {
            card_name: String::from("DMOD"),
            rarity: Rarity::SR,
            newly_unlocked_packs: HashSet::from([String::from(PACK_3)])
        }));
    }

    #[test]
    fn test_multiple_pack_one_pack_alrdy_gen_one_sr_alrdy_crafted_diff_set() {
        let pack_info = HashMap::from([
            (String::from(PACK_1), pack_1_contents()),
            (String::from(PACK_2), pack_2_contents()),
            (String::from(PACK_3), pack_3_contents()),
        ]);

        let (cards_to_craft, packs_already_unlocked) = sr_to_craft(
            vec![
                String::from(PACK_1)
            ],
            vec![CraftedCard {
                name: String::from("BLS"),
                rarity: Rarity::SR,
            }],
            pack_info,
        );

        assert_eq!(cards_to_craft.len(), 1);
        assert_eq!(packs_already_unlocked.len(), 2);
        assert!(cards_to_craft.contains(&CardToCraft {
            card_name: String::from("DMOD"),
            rarity: Rarity::SR,
            newly_unlocked_packs: HashSet::from([String::from(PACK_3)])
        }));
    }

    #[test]
    fn test_multiple_pack_everything_alrdy_unlocked() {
        let pack_info = HashMap::from([
            (String::from(PACK_1), pack_1_contents()),
            (String::from(PACK_2), pack_2_contents()),
            (String::from(PACK_3), pack_3_contents()),
        ]);

        let (cards_to_craft, packs_already_unlocked) = sr_to_craft(
            vec![
                String::from(PACK_1),
                String::from(PACK_2),
                String::from(PACK_3)
            ],
            vec![],
            pack_info,
        );

        assert_eq!(cards_to_craft.len(), 0);
        assert_eq!(packs_already_unlocked.len(), 3);
    }
}
