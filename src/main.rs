use clap::{Args, Parser, ValueEnum};
use futures::StreamExt;
use std::str::FromStr;

mod ban_list_writer;
mod throttle;
mod yaml_yugi;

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

    let ban_lists = ban_list_client.get_banlists().await?;

    if let Some(show) = cli.operation.show {
        match show {
            Show::All => {
                for name in ban_lists {
                    std::println!("{}", name);
                }
            },
            Show::Current => todo!(),
            Show::Next => todo!(),
        }
    }

    if let Some(version) = cli.operation.generate {
        let name = yaml_yugi::BanListName::from_str(&version)?;

        println!("Retrieving ban list {}", name);
        let content = ban_list_client.get_banlist_content(&name).await?;
        println!("Completed retrieving ban list");

        let mut ban_list_entries = Vec::<ban_list_writer::EDOProBanListEntry>::new();

        let throttler = throttle::Throttler::new(10, cli.debug);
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
        ban_list_writer::write(name.as_str(), ban_list_entries, cli.output_dir).unwrap();
        println!("Completed writing ban list");
    }

    Ok(())
}