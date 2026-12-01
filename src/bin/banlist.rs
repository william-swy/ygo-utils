use clap::{Args, Parser, ValueEnum};
use futures::StreamExt;
use std::str::FromStr;

use ygo_utils::{ban_list_writer, throttle, yaml_yugi};

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(flatten)]
    operation: Operations,
    #[arg(short, long)]
    debug: bool,
    #[arg(short, long, requires = "generate")]
    output_dir: Option<String>,
}

#[derive(Args)]
#[group(required = true, multiple = false)]
struct Operations {
    #[arg(short, long, value_enum)]
    show: Option<Show>,
    #[arg(short, long)]
    generate: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
enum Show {
    All,
    Current,
    Next,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    let ban_list_client = yaml_yugi::Client::new()?;

    // Assume the dates are returned in order
    let ban_lists = ban_list_client.get_banlists().await?;

    if let Some(show) = cli.operation.show {
        let current_date = chrono::Local::now().date_naive();

        match show {
            Show::All => {
                println!("All ban lists:");
                for name in ban_lists {
                    std::println!("{}", name);
                }
            },
            Show::Current => {
                let mut curr_ban_list = None;
                let mut iter = ban_lists.iter().peekable();
                while let Some(current) = iter.next() {
                    let next = iter.peek();

                    if current.effective_date <= current_date && next.is_some_and(|x| x.effective_date > current_date) {
                        curr_ban_list = Some(current);
                        break;
                    }
                    if next.is_none() {
                        curr_ban_list = Some(current);
                    }
                }

                println!("Current known banlist:");
                match curr_ban_list {
                    Some(banlist) => {
                        println!("{}", banlist);
                    },
                    None => {
                        println!("{}", ban_lists.last().expect("No banlists obtained"));
                    },
                }
            },
            Show::Next => {
                let mut next = None;
                for name in ban_lists.iter() {
                    if name.effective_date > current_date {
                        next = Some(name);
                        break;
                    }
                }
                match next {
                    Some(banlist) => {
                        println!("Next effective banlist:");
                        println!("{}", banlist);
                    },
                    None => {
                        println!("No known next effective banlist");
                        println!("Latest known banlist: ");
                        println!("{}", ban_lists.last().expect("No banlists obtained"));
                    },
                }
            },
        }
    }

    if let Some(version) = cli.operation.generate {
        let name = yaml_yugi::BanListName::from_str(&version)?;

        println!("Retrieving ban list {}", name);
        let content = ban_list_client.get_banlist_content(&name).await?;
        println!("Completed retrieving ban list");

        let mut ban_list_entries = Vec::<ban_list_writer::EDOProBanListEntry>::new();

        let throttler = throttle::Throttler::new(15, cli.debug);
        let client = ygo_api::Client::builder().build()?;

        println!("Retrieving cards");
        let results = futures::stream::iter(content.regulation)
            .map(|(konami_id, count)| {
                let throttler = &throttler;
                let client = &client;
                async move
                {
                    let request = ygo_api::card_info::Request::builder()
                        .konami_id(konami_id.parse()?)
                        .misc(true)
                        .build();
                    throttler.invoke().await;
                    let res = client.get(request).await?;

                    if res.data.len() > 1 {
                        Err("Found {} matches, expected 1".into())
                    } else {
                        res.data
                            .into_iter()
                            .next()
                            .ok_or::<Box<dyn std::error::Error>>("Found no results".into())
                            .map(|card| (card.name, card.card_images, count))
                    }
                }
            })
            .buffer_unordered(2)
            .fuse();

        tokio::pin!(results);

        while let Some(res) = results.next().await {
            let (name, images, count) = res?;

            for card_art in images {
                ban_list_entries.push(ban_list_writer::EDOProBanListEntry {
                    ygo_pro_id: card_art.id,
                    count: count,
                    card_name: name.to_owned(),
                });
            }
        }
        println!("Completed retrieving cards");

        println!("Writing ban list");
        ban_list_writer::write(&name.effective_date.to_string(), ban_list_entries, cli.output_dir).unwrap();
        println!("Completed writing ban list");
    }

    Ok(())
}