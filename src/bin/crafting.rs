use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};

use clap::{Args, Parser};

use ygo_utils::crafting::{CraftedCard, sr_to_craft, unlockable_packs};
use ygo_utils::packs::{CardInfo, PackContents, Rarity, get_all_secret_packs, get_pack_contents};

const DIR: &str = "output";

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(flatten)]
    operation: Operations,
    #[arg(short, long)]
    refresh_cache: bool,
}

#[derive(Args)]
#[group(required = true, multiple = false)]
struct Operations {
    #[arg(short, long, num_args = 0..=1)]
    cards_generated: Option<Option<String>>,
    #[arg(short, long, num_args = 0..=1)]
    packs_unlocked: Option<Option<String>>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    let packs_unlocked = cli
        .operation
        .packs_unlocked
        .as_ref()
        .and_then(|inner| inner.as_ref())
        .map(|f| {
            let content = fs::read_to_string(&f).expect(&format!("Could not read file {}", &f));
            content
                .lines()
                .into_iter()
                .filter(|l| !l.trim().is_empty())
                .map(String::from)
                .collect::<Vec<String>>()
        })
        .unwrap_or(vec![]);

    let cards_crafted = cli
        .operation
        .cards_generated
        .as_ref()
        .and_then(|inner| inner.as_ref())
        .map(|f| {
            let content = fs::read_to_string(&f).expect(&format!("Could not read file {}", &f));
            content
                .lines()
                .into_iter()
                .filter(|l| !l.trim().is_empty())
                .map(|s| CraftedCard {
                    name: String::from(s),
                    rarity: Rarity::SR,
                })
                .collect::<Vec<CraftedCard>>()
        })
        .unwrap_or(vec![]);

    fs::create_dir_all(DIR)?;

    let pack_info_file = std::path::Path::new(DIR).join("pack_info.json");

    if fs::exists(&pack_info_file)? && (!cli.refresh_cache) {
        println!("[INFO] Found cache, Skipping obtaining pack info");
    } else {
        if cli.refresh_cache {
            println!("[INFO] Refreshing cache, obtaining pack info");
        } else {
            println!("[INFO] Did not find cache, obtaining pack info");
        }

        let mut pack_info = HashMap::<String, PackContents>::new();

        let packs = get_all_secret_packs().await?;
        let length = packs.len();
        println!("[INFO] Obtained {} packs", length);
        for (idx, pack) in packs.into_iter().enumerate() {
            let content = get_pack_contents(&pack).await?;
            print!("\r\x1B[2K[INFO] Processing pack {}/{}...", idx+1, length);
            io::stdout().flush().unwrap();

            pack_info.insert(pack.name, content);

            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        }

        let json_str = serde_json::to_string_pretty(&pack_info)?;

        fs::write(&pack_info_file, json_str)?;
    }

    let pack_info: HashMap<String, PackContents> =
        serde_json::from_str(fs::read_to_string(&pack_info_file)?.as_str())?;

    println!("[INFO] Using {} packs", pack_info.len());

    if cli.operation.cards_generated.as_ref().is_some() {
        let all_cards = pack_info
            .values()
            .flat_map(|p| p.cards.iter())
            .collect::<Vec<&CardInfo>>();

        for card in &cards_crafted {
            if all_cards
                .iter()
                .filter(|c| c.name == card.name && c.rarity == card.rarity)
                .next()
                .is_none()
            {
                println!("[ERROR] could not find crafted card {}", card.name);
                return Ok(());
            }
        }

        let packs = unlockable_packs(&cards_crafted, &pack_info);
        println!("Packs already unlocked:");
        for pack in packs {
            println!("{}", pack);
        }
    }

    if cli.operation.packs_unlocked.is_some() {
        for pack in &packs_unlocked {
            if !pack_info.contains_key(pack) {
                println!("[ERROR] could not find generated pack {}", pack);
                return Ok(());
            }
        }

        let (cards_to_craft, packs_already_unlocked) =
            sr_to_craft(packs_unlocked, vec![], pack_info);

        println!("Packs already unlocked:");
        for pack in packs_already_unlocked {
            println!("{}", pack);
        }
        println!();

        println!("SR cards to craft:");
        for card in cards_to_craft {
            println!(
                "{} -- [{}]",
                card.card_name,
                card.newly_unlocked_packs
                    .into_iter()
                    .collect::<Vec<String>>()
                    .join(", ")
            );
        }
    }

    Ok(())
}
